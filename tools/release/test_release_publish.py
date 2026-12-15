"""Both release workflows share one GitHub release, in either finishing order."""

import hashlib
import io
import json
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import unittest
from zipfile import ZipFile

import release_publish
from release_publish import LINUX, WINDOWS

REPO = "owner/sf1-port"
TAG = "v9.9.9"
COMMIT = "a" * 40


class FakeGitHub:
    """Enough of `gh` for publishing: one repository, its tag and its releases."""

    def __init__(self):
        self.releases = {}
        self.stored = {}
        self.calls = []
        self.before_create = None
        self.extra = []

    def view(self, tag):
        release = self.releases.get(tag)
        if release is None:
            return None
        return json.loads(json.dumps(release))

    def __call__(self, *args, check=True):
        self.calls.append(args)
        result = self.run(list(args))
        if check and result.returncode:
            raise SystemExit(result.stderr)
        return result

    def run(self, args):
        ok = lambda out="": subprocess.CompletedProcess(args, 0, out, "")
        fail = lambda err: subprocess.CompletedProcess(args, 1, "", err)
        if args[:1] == ["api"] and "--paginate" in args:
            return ok("".join(f"{t}\n" for t in list(self.releases) + self.extra))
        if args[:1] == ["api"]:
            if args[1].endswith(f"/git/ref/tags/{TAG}"):
                return ok(json.dumps({"object": {"type": "tag", "sha": "t" * 40}}))
            return ok(json.dumps({"object": {"type": "commit", "sha": COMMIT}}))
        verb, tag = args[1], args[2]
        if verb == "view":
            release = self.view(tag)
            return ok(json.dumps(release)) if release else fail("release not found")
        if verb == "create":
            if self.before_create:
                self.before_create()
                self.before_create = None
            if tag in self.releases:
                return fail("a release with the same tag name already exists")
            self.releases[tag] = {"tagName": tag, "isDraft": "--draft" in args, "isPrerelease": False,
                                  "assets": [], "url": f"https://example.test/{tag}",
                                  "body": args[args.index("--notes") + 1]}
            return ok()
        release = self.releases[tag]
        if verb == "upload":
            path = Path(args[3])
            existing = [a for a in release["assets"] if a["name"] == path.name]
            if existing and "--clobber" not in args:
                return fail("asset already exists")
            release["assets"] = [a for a in release["assets"] if a["name"] != path.name]
            data = path.read_bytes()
            self.stored[path.name] = data
            release["assets"].append({"name": path.name, "state": "uploaded", "size": len(data),
                                      "digest": "sha256:" + hashlib.sha256(data).hexdigest()})
            return ok()
        if verb == "edit":
            release["isDraft"] = False
            return ok()
        if verb == "download":
            folder = Path(args[args.index("--dir") + 1])
            patterns = [args[i + 1] for i, a in enumerate(args) if a == "--pattern"]
            for name in patterns:
                (folder / name).write_bytes(self.stored[name])
            return ok()
        raise AssertionError(f"unexpected gh call {args}")


def package(folder, platform, stamp="1"):
    root = f"sf1-port-{TAG}-{platform.name}-x86_64"
    build = f"Tag: {TAG}\nSource commit: {COMMIT}\nPackaged: {stamp}\n".encode()
    archive = Path(folder) / platform.archive_name(TAG)
    if platform is WINDOWS:
        with ZipFile(archive, "w") as zipped:
            zipped.writestr(f"{root}/BUILD.txt", build)
    else:
        with tarfile.open(archive, "w:gz") as tarred:
            info = tarfile.TarInfo(f"{root}/BUILD.txt")
            info.size = len(build)
            tarred.addfile(info, io.BytesIO(build))
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    archive.with_name(archive.name + ".sha256").write_text(f"{digest}  {archive.name}\n", encoding="utf-8")
    return archive


class PublishTests(unittest.TestCase):
    def setUp(self):
        self.github = FakeGitHub()
        self.original = release_publish.gh
        release_publish.gh = self.github
        self.folder = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.folder)
        self.addCleanup(setattr, release_publish, "gh", self.original)

    def publish(self, platform, stamp="1"):
        folder = Path(self.folder) / f"{platform.name}-{stamp}"
        folder.mkdir()
        release_publish.publish(platform, REPO, TAG, COMMIT, package(folder, platform, stamp))

    def names(self):
        return sorted(a["name"] for a in self.github.releases[TAG]["assets"])

    def test_windows_first_publishes_and_linux_then_attaches_to_the_public_release(self):
        self.publish(WINDOWS)
        self.assertFalse(self.github.releases[TAG]["isDraft"])
        self.publish(LINUX)
        release = self.github.releases[TAG]
        self.assertFalse(release["isDraft"])
        self.assertEqual(len(self.names()), 4)

    def test_linux_first_leaves_a_draft_that_windows_publishes_with_both_archives(self):
        self.publish(LINUX)
        self.assertTrue(self.github.releases[TAG]["isDraft"])
        self.assertFalse(any(call[:2] == ("release", "edit") for call in self.github.calls))
        self.publish(WINDOWS)
        self.assertFalse(self.github.releases[TAG]["isDraft"])
        self.assertEqual(self.names(), sorted([
            WINDOWS.archive_name(TAG), WINDOWS.archive_name(TAG) + ".sha256",
            LINUX.archive_name(TAG), LINUX.archive_name(TAG) + ".sha256"]))

    def test_a_release_the_other_workflow_creates_first_is_used_not_duplicated(self):
        def other_workflow_creates():
            self.github.releases[TAG] = {"tagName": TAG, "isDraft": True, "isPrerelease": False,
                                         "assets": [], "url": "u", "body": release_publish.DRAFT_NOTES}
        self.github.before_create = other_workflow_creates
        self.publish(LINUX)
        self.assertTrue(self.github.releases[TAG]["isDraft"])
        self.assertEqual(len(self.names()), 2)

    def test_a_second_release_for_the_tag_stops_the_run(self):
        self.github.extra = [TAG]
        with self.assertRaises(SystemExit):
            self.publish(LINUX)

    def test_a_rerun_keeps_the_published_archive_and_checks_its_downloads(self):
        self.publish(WINDOWS)
        self.publish(LINUX, stamp="1")
        before = dict(self.github.stored)
        self.publish(LINUX, stamp="2")
        self.assertEqual(self.github.stored, before)

    def test_a_rerun_replaces_its_own_archive_on_an_automated_draft(self):
        self.publish(LINUX, stamp="1")
        self.publish(LINUX, stamp="2")
        self.assertIn(b"Packaged: 2", self.packaged())

    def packaged(self):
        data = self.github.stored[LINUX.archive_name(TAG)]
        with tarfile.open(fileobj=io.BytesIO(data)) as tarred:
            return tarred.extractfile(f"sf1-port-{TAG}-linux-x86_64/BUILD.txt").read()

    def test_a_hand_made_draft_with_a_different_archive_stops_the_run(self):
        self.github.releases[TAG] = {"tagName": TAG, "isDraft": True, "isPrerelease": False, "url": "u",
                                     "body": "notes by hand",
                                     "assets": [{"name": LINUX.archive_name(TAG), "state": "uploaded",
                                                 "size": 1, "digest": "sha256:00"}]}
        with self.assertRaises(SystemExit):
            self.publish(LINUX)

    def test_an_archive_from_another_commit_is_refused_before_any_upload(self):
        folder = Path(self.folder) / "other"
        folder.mkdir()
        archive = package(folder, LINUX)
        with self.assertRaises(SystemExit):
            release_publish.publish(LINUX, REPO, TAG, "b" * 40, archive)
        self.assertEqual(self.github.releases, {})


if __name__ == "__main__":
    unittest.main()
