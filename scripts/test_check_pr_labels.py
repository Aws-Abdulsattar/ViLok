"""Offline regression tests for the PR label check."""

import contextlib
import io
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from check_pr_labels import blocking_labels, main


def event(*names):
    return {"pull_request": {"labels": [{"name": n} for n in names]}}


class LabelPolicyTests(unittest.TestCase):
    def test_no_labels_pass(self):
        self.assertEqual(blocking_labels(event()), [])

    def test_wocs_and_regular_labels_are_ignored(self):
        self.assertEqual(blocking_labels(event("wocs", "level 3", "bug")), [])

    def test_all_policy_labels_are_recognized(self):
        self.assertEqual(
            blocking_labels(event("needs tests", "DO NOT MERGE", "needs docs", "needs decision")),
            ["do not merge", "needs decision", "needs docs", "needs tests"],
        )

    def test_duplicate_and_case_variant_are_normalized(self):
        self.assertEqual(blocking_labels(event("needs docs", "NEEDS DOCS")), ["needs docs"])

    def test_unknown_names_cannot_become_blockers(self):
        self.assertEqual(blocking_labels(event("need tests", "::error::unknown")), [])

    def test_malformed_events_fail(self):
        for value in (None, {}, {"pull_request": {}}, {"pull_request": {"labels": [None]}},
                      {"pull_request": {"labels": [{"name": 1}]}}):
            with self.subTest(value=value):
                with self.assertRaises(ValueError):
                    blocking_labels(value)

    def test_cli_exit_codes(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "event.json"
            for payload, code in ((event("bug"), 0), (event("needs docs"), 1), ({}, 2)):
                with self.subTest(code=code):
                    path.write_text(json.dumps(payload), encoding="utf-8")
                    with patch.dict("os.environ", {"GITHUB_EVENT_PATH": str(path)}):
                        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                            self.assertEqual(main(), code)

    def test_missing_event_path_fails_closed(self):
        with patch.dict("os.environ", {}, clear=True), contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(main(), 2)


if __name__ == "__main__":
    unittest.main()
