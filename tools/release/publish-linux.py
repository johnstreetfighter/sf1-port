"""Attach a verified Linux archive to the tag's GitHub release and check the downloads.

The Windows workflow makes the release public; see release_publish.py.
"""

from release_publish import LINUX, main

if __name__ == "__main__":
    main(LINUX, __doc__)
