"""Publish a verified Windows package and check the GitHub downloads.

The Windows workflow makes the release public; see release_publish.py.
"""

from release_publish import WINDOWS, main

if __name__ == "__main__":
    main(WINDOWS, __doc__)
