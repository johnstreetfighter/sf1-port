"""Publish verified release packages to one GitHub release and check the downloads.

Both release workflows run on the same version tag, so either can reach GitHub
first. The Windows workflow is the publisher: it creates the release as a draft
if no workflow has yet, uploads its ZIP, then makes the release public and
latest. The Linux workflow attaches: it creates the same draft if no workflow
has yet, uploads its archive, and leaves publishing to Windows. If Windows has
already published, Linux adds its archive to the public release.

GitHub lets one tag hold several draft releases, so two workflows creating at
the same moment would make two. The workflows' publish jobs therefore share one
concurrency group and run one at a time, and a run stops if it ever finds more
than one release for its tag.

A rerun can build different package bytes because each package records its
build time. Files already on a published release are kept, and the run checks
those downloads instead of replacing them.
"""

from dataclasses import dataclass
import hashlib
import io
import json
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
from tempfile import TemporaryDirectory
from zipfile import ZipFile

AUTOMATED_DRAFT = "<!-- sf1-port automated Windows release -->"
DRAFT_NOTES = (
    "Extract the Windows ZIP or the Linux archive and follow QUICKSTART.txt to supply "
    "your own ROM set. Each package was built from the release tag and verified.\n\n"
    + AUTOMATED_DRAFT
)
TAG_PATTERN = r"v[0-9]+\.[0-9]+\.[0-9]+"


@dataclass(frozen=True)
class Platform:
    name: str
    suffix: str
    publishes: bool

    def archive_name(self, tag):
        return f"sf1-port-{tag}-{self.name}-x86_64{self.suffix}"

    def manifest(self, archive, tag):
        package = f"sf1-port-{tag}-{self.name}-x86_64"
        if self.suffix == ".zip":
            with ZipFile(archive) as zipped:
                return zipped.read(f"{package}/BUILD.txt").decode("utf-8-sig").splitlines()
        with tarfile.open(archive, "r:gz") as tarred:
            member = tarred.extractfile(f"{package}/BUILD.txt")
            if member is None:
                raise SystemExit("Archive BUILD.txt is not a regular file")
            return io.TextIOWrapper(member, encoding="utf-8-sig").read().splitlines()


WINDOWS = Platform("windows", ".zip", publishes=True)
LINUX = Platform("linux", ".tar.gz", publishes=False)


def gh(*args, check=True):
    rtk = shutil.which("rtk")
    command = [rtk, "proxy", "gh"] if rtk else ["gh"]
    result = subprocess.run(
        command + list(args), capture_output=True, text=True, encoding="utf-8",
        timeout=180, check=False,
    )
    if check and result.returncode:
        raise SystemExit(result.stderr.strip() or result.stdout.strip() or "GitHub CLI failed")
    return result


def release_view(repo, tag):
    result = gh(
        "release", "view", tag, "--repo", repo, "--json",
        "tagName,isDraft,isPrerelease,assets,url,body", check=False,
    )
    if result.returncode == 0:
        return json.loads(result.stdout)
    if result.stderr.strip().lower() == "release not found":
        return None
    raise SystemExit(result.stderr.strip() or "Could not inspect GitHub release")


def verify_remote_tag(repo, tag, commit):
    ref = json.loads(gh("api", f"repos/{repo}/git/ref/tags/{tag}").stdout)["object"]
    if ref["type"] != "tag":
        raise SystemExit("GitHub release tag must be annotated")
    tagged = json.loads(gh("api", f"repos/{repo}/git/tags/{ref['sha']}").stdout)["object"]
    if tagged["type"] != "commit" or tagged["sha"] != commit:
        raise SystemExit("GitHub release tag no longer points to the built commit")


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def package_files(platform, archive, tag, commit):
    expected = platform.archive_name(tag)
    if archive.name != expected:
        raise SystemExit(f"Expected archive named {expected}")
    sidecar = archive.with_name(archive.name + ".sha256")
    archive_hash = sha256(archive)
    if sidecar.read_text(encoding="utf-8").strip() != f"{archive_hash}  {archive.name}":
        raise SystemExit(f"SHA-256 sidecar does not match {archive.name}")
    manifest = platform.manifest(archive, tag)
    if f"Tag: {tag}" not in manifest or f"Source commit: {commit}" not in manifest:
        raise SystemExit("Package build identity does not match the release tag and source commit")
    return {archive: archive_hash, sidecar: sha256(sidecar)}


def assets_by_name(release):
    return {asset["name"]: asset for asset in release["assets"]}


def asset_matches(asset, path, digest):
    return (
        asset is not None
        and asset["state"] == "uploaded"
        and asset["size"] == path.stat().st_size
        and asset.get("digest") == f"sha256:{digest}"
    )


def upload_plan(release, files):
    """Name the files to upload, and whether each replaces an existing asset.

    A draft takes this run's files: an asset left by an earlier automated run is
    replaced, anything else stops the run. A published release keeps what it
    has; only files it lacks are added.
    """
    assets = assets_by_name(release)
    plan = []
    for path, digest in files.items():
        existing = assets.get(path.name)
        if existing is None:
            plan.append((path, False))
        elif asset_matches(existing, path, digest) or not release["isDraft"]:
            continue
        elif AUTOMATED_DRAFT in (release.get("body") or ""):
            plan.append((path, True))
        else:
            raise SystemExit(f"Draft already contains a different {path.name}")
    return plan


def ensure_release(repo, tag):
    release = release_view(repo, tag)
    if release is None:
        created = gh(
            "release", "create", tag, "--repo", repo, "--verify-tag",
            "--draft", "--title", tag, "--generate-notes", "--notes", DRAFT_NOTES,
            check=False,
        )
        # The other workflow may have created it in the meantime: use that one.
        release = release_view(repo, tag)
        if release is None:
            raise SystemExit(created.stderr.strip() or "Could not create the GitHub release")
    if release["tagName"] != tag or release["isPrerelease"]:
        raise SystemExit("Expected a stable GitHub release for the requested tag")
    check_single_release(repo, tag)
    return release


def check_single_release(repo, tag):
    listed = gh("api", "--paginate", f"repos/{repo}/releases?per_page=100", "--jq", ".[].tag_name").stdout
    count = listed.split().count(tag)
    if count != 1:
        raise SystemExit(f"Expected one GitHub release for {tag}, found {count}: remove the extra by hand")


def upload(repo, tag, release, files):
    for path, replace in upload_plan(release, files):
        gh("release", "upload", tag, str(path), "--repo", repo, *(["--clobber"] if replace else []))
    return release_view(repo, tag)


def verify_uploaded(release, files):
    assets = assets_by_name(release)
    for path, digest in files.items():
        if not asset_matches(assets.get(path.name), path, digest):
            raise SystemExit(f"GitHub upload digest or size differs for {path.name}")


def verify_downloads(platform, repo, tag, commit, archive_name, release, expected=None):
    with TemporaryDirectory(prefix="sf1-release-download-") as folder:
        gh(
            "release", "download", tag, "--repo", repo, "--dir", folder,
            "--pattern", archive_name, "--pattern", f"{archive_name}.sha256",
        )
        downloaded = package_files(platform, Path(folder) / archive_name, tag, commit)
        assets = assets_by_name(release)
        for path, digest in downloaded.items():
            if not asset_matches(assets.get(path.name), path, digest):
                raise SystemExit(f"GitHub download digest or size differs for {path.name}")
        if expected is not None:
            if {path.name: digest for path, digest in downloaded.items()} != expected:
                raise SystemExit("GitHub downloads differ from the verified upload files")
    print(f"Verified the published {archive_name} and SHA-256 sidecar at {release['url']}")


def publish(platform, repo, tag, commit, archive):
    if not re.fullmatch(TAG_PATTERN, tag):
        raise SystemExit("Expected a stable release tag in vMAJOR.MINOR.PATCH form")
    if not re.fullmatch(r"[0-9a-f]{40}", commit):
        raise SystemExit("Expected a full source commit SHA")

    files = package_files(platform, archive, tag, commit)
    verify_remote_tag(repo, tag, commit)
    release = ensure_release(repo, tag)

    expected = None
    if release["isDraft"]:
        release = upload(repo, tag, release, files)
        if release is None:
            raise SystemExit("The GitHub release disappeared during upload")
        verify_uploaded(release, files)
        expected = {path.name: digest for path, digest in files.items()}
        if not platform.publishes:
            if release["isDraft"]:
                print(f"Attached {archive.name} to the draft; the Windows workflow publishes it")
                return
        else:
            verify_remote_tag(repo, tag, commit)
            gh("release", "edit", tag, "--repo", repo, "--verify-tag", "--draft=false", "--latest")
            release = release_view(repo, tag)
    else:
        release = upload(repo, tag, release, files)

    if release is None or release["tagName"] != tag or release["isDraft"] or release["isPrerelease"]:
        raise SystemExit("Could not confirm the stable GitHub release is published")
    verify_downloads(platform, repo, tag, commit, archive.name, release, expected)


def main(platform, description):
    import argparse

    parser = argparse.ArgumentParser(description=description)
    parser.add_argument("repo", help="GitHub owner/repository")
    parser.add_argument("tag")
    parser.add_argument("commit")
    parser.add_argument("archive", type=Path)
    args = parser.parse_args()
    publish(platform, args.repo, args.tag, args.commit, args.archive)
