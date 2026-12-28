"""Read a GitHub PR event and check maintainer-defined merge-blocking labels."""

import json
import os
import sys
from pathlib import Path

BLOCKING_LABELS = frozenset({
    "do not merge",
    "needs tests",
    "needs docs",
    "needs decision",
})


def blocking_labels(event):
    """Return only fixed policy labels; reject malformed event payloads."""
    if not isinstance(event, dict) or not isinstance(event.get("pull_request"), dict):
        raise ValueError("Missing pull request in event")
    labels = event["pull_request"].get("labels")
    if not isinstance(labels, list):
        raise ValueError("Missing pull request labels in event")
    known = set()
    for label in labels:
        if not isinstance(label, dict) or not isinstance(label.get("name"), str):
            raise ValueError("Invalid pull request label in event")
        name = label["name"].casefold()
        if name in BLOCKING_LABELS:
            known.add(name)
    return sorted(known)


def main():
    try:
        event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text(encoding="utf-8"))
        blocked = blocking_labels(event)
    except (KeyError, OSError, ValueError):
        print("Unable to read a valid GitHub pull request event.", file=sys.stderr)
        return 2
    if blocked:
        print("Maintainer review is pending: " + ", ".join(blocked), file=sys.stderr)
        return 1
    print("No maintainer merge-blocking labels present.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
