"""Exercise the release job with local upstream and fork repositories."""
import json
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import zed_registry as zed


def git(repo, *args):
    return subprocess.check_output(["git", *args], cwd=repo, text=True).strip()


class RegistryTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.registry = self.root / "registry"
        self.fork = self.root / "fork"
        self.registry.mkdir()
        git(self.registry, "init", "-q", "-b", "main")
        (self.registry / "extensions.toml").write_text(
            '[agnix]\nversion = "0.61.0"\n[other]\nversion = "2.0.0"\n'
        )
        git(self.registry, "add", "extensions.toml")
        git(self.registry, "update-index", "--add", "--cacheinfo", f"160000,{'1'*40},extensions/agnix")
        git(self.registry, "commit", "-qm", "Initial registry")
        git(self.root, "clone", "-q", "--bare", str(self.registry), str(self.fork))
        (self.registry / "upstream").touch()
        git(self.registry, "add", "upstream")
        git(self.registry, "commit", "-qm", "New upstream commit")
        self.pulls = []
        self.calls = []
        mock = patch.object(zed, "gh", self.github)
        mock.start()
        self.addCleanup(mock.stop)

    def github(self, *args):
        self.assertIn("zed-industries/extensions", args)
        self.calls.append(args)
        if args[:2] == ("pr", "list"):
            return json.dumps(self.pulls)
        if args[:2] == ("pr", "create"):
            head = args[args.index("--head") + 1]
            self.assertTrue(head.startswith("avifenesh:"))
            self.pulls.append({"number": 12, "title": args[args.index("--title") + 1], "headRefName": head.split(":")[1],
                               "headRepository": {"nameWithOwner": "avifenesh/extensions"}})
            return "https://github.com/zed-industries/extensions/pull/12"
        self.assertEqual(args[:3], ("pr", "edit", "12"))
        self.pulls[0]["title"] = args[args.index("--title") + 1]
        return ""

    def submit(self, version, sha):
        with tempfile.TemporaryDirectory(dir=self.root) as path:
            zed.submit(Path(path), version, sha, str(self.registry), str(self.fork))

    def test_create_reuse_retry_and_stale_release(self):
        self.submit("0.68.0", "2"*40)
        branch = self.pulls[0]["headRefName"]
        self.assertEqual(git(self.fork, "show", f"{branch}:upstream"), "")
        self.submit("0.69.0", "3"*40)
        head = git(self.fork, "rev-parse", branch)
        self.submit("0.69.0", "3"*40)
        self.submit("0.67.0", "4"*40)
        self.assertEqual(len(self.pulls), 1)
        self.assertEqual(git(self.fork, "rev-parse", branch), head)
        self.assertEqual(git(self.fork, "rev-parse", f"{branch}:extensions/agnix"), "3"*40)
        self.assertEqual(git(self.fork, "show", f"{branch}:extensions.toml"),
                         '[agnix]\nversion = "0.69.0"\n[other]\nversion = "2.0.0"')
        self.assertTrue(any("--title" in call and "Update agnix to v0.69.0" in call for call in self.calls))

    def test_retry_after_push_before_pr_creation(self):
        self.submit("0.69.0", "3"*40)
        branch = self.pulls.pop()["headRefName"]
        head = git(self.fork, "rev-parse", branch)
        self.submit("0.69.0", "3"*40)
        self.assertEqual(self.pulls[0]["headRefName"], branch)
        self.assertEqual(git(self.fork, "rev-parse", branch), head)

    def test_already_published(self):
        self.submit("0.61.0", "1"*40)
        self.assertEqual(self.pulls, [])

    def test_workflow_runs_submitter(self):
        workflow = (Path(__file__).parents[1] / ".github/workflows/release.yml").read_text()
        job = workflow.split("\n  zed:\n")[1].split("\n  version-docs:")[0]
        self.assertIn("python3 scripts/zed_registry.py", job)
        self.assertNotIn("--repo avifenesh/extensions", job)


if __name__ == "__main__":
    unittest.main()
