"""Submit a released agnix version to the upstream Zed extension registry."""

import json
import os
import re
import subprocess
import tempfile
import tomllib
from pathlib import Path

UPSTREAM = "zed-industries/extensions"
FORK = "avifenesh/extensions"
OWNER = FORK.split("/")[0]
GITLINK = "extensions/agnix"


def gh(*args):
    return subprocess.check_output(["gh", *args], text=True).strip()


def version_key(version):
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        raise ValueError(f"Expected a stable release, got {version!r}")
    return tuple(map(int, version.split(".")))


def pending_pr():
    pulls = json.loads(gh(
        "pr", "list", "--repo", UPSTREAM, "--author", OWNER, "--base", "main",
        "--state", "open", "--json", "number,title,headRefName,headRepository",
    ))
    matches = [
        pr for pr in pulls
        if (pr["headRepository"] or {}).get("nameWithOwner") == FORK
        and re.fullmatch(r"update-agnix-v[0-9]+\.[0-9]+\.[0-9]+(?:-upstream)?", pr["headRefName"])
    ]
    if len(matches) > 1:
        raise RuntimeError("Multiple pending agnix updates in the Zed registry")
    return matches[0] if matches else None


def submit(work, version, sha, upstream, fork):
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=work, text=True).strip()

    def current():
        return tomllib.loads(manifest.read_text(encoding="utf-8"))["agnix"]["version"]

    requested = version_key(version)
    manifest = work / "extensions.toml"
    git("clone", "--quiet", "--filter=blob:none", "--single-branch", "--branch", "main", upstream, ".")
    git("remote", "add", "fork", fork)
    if version_key(current()) >= requested:
        if current() == version and git("rev-parse", f"HEAD:{GITLINK}") != sha:
            raise RuntimeError("Upstream has this version at a different commit")
        print(f"Zed registry already at {current()}")
        return

    pr = pending_pr()
    branch = pr["headRefName"] if pr else f"update-agnix-v{version}-upstream"
    # A rerun can find a pushed branch even if PR creation failed.
    if pr or git("ls-remote", "--heads", "fork", f"refs/heads/{branch}"):
        git("fetch", "--quiet", "--no-tags", "fork", f"refs/heads/{branch}")
        git("checkout", "--quiet", "--detach", "FETCH_HEAD")
        changed = set(git("diff", "--name-only", "origin/main...HEAD").splitlines())
        if not changed.issubset({"extensions.toml", GITLINK}):
            raise RuntimeError(f"Unexpected files in {branch}")
        if version_key(current()) > requested:
            print(f"Skipping an older release. Pending version is {current()}")
            return

    title = f"Update agnix to v{version}"
    text = manifest.read_text(encoding="utf-8")
    start = text.index("[agnix]\n")
    end = text.find("\n[", start)
    end = len(text) if end < 0 else end
    section, count = re.subn(r'(?m)^version = "[^"]+"$', f'version = "{version}"', text[start:end])
    if count != 1:
        raise RuntimeError("Expected one version in [agnix]")
    manifest.write_text(text[:start] + section + text[end:], encoding="utf-8")
    if current() != version:
        raise RuntimeError("The agnix registry version did not change")
    git("add", "extensions.toml")
    git("update-index", "--cacheinfo", f"160000,{sha},{GITLINK}")
    if git("diff", "--cached", "--name-only"):
        git("commit", "-m", title)
        try:
            git("push", "fork", f"HEAD:refs/heads/{branch}")
        except subprocess.CalledProcessError as exc:
            raise RuntimeError(
                "Zed fork push failed. If GitHub rejected upstream workflow changes, "
                "check COMMITTER_TOKEN workflow permissions (docs/RELEASING.md)."
            ) from exc

    if pr:
        if pr["title"] != title:
            gh("pr", "edit", str(pr["number"]), "--repo", UPSTREAM, "--title", title)
        print(f"https://github.com/{UPSTREAM}/pull/{pr['number']}")
    else:
        print(gh(
            "pr", "create", "--repo", UPSTREAM, "--base", "main",
            "--head", f"{OWNER}:{branch}", "--title", title,
            "--body", "- [x] I've read [the contribution guidelines](https://github.com/zed-industries/extensions/blob/main/CONTRIBUTING.md) and followed the relevant guidance for adding or updating my extension.",
        ))


if __name__ == "__main__":
    tag = os.environ["GITHUB_REF_NAME"]
    version = tag.removeprefix("v")
    version_key(version)
    metadata = tomllib.loads(Path("editors/zed/extension.toml").read_text(encoding="utf-8"))
    if metadata["id"] != "agnix" or metadata["version"] != version:
        raise SystemExit("Zed manifest does not match the release tag")
    sha = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    with tempfile.TemporaryDirectory() as work:
        submit(Path(work), version, sha, f"https://github.com/{UPSTREAM}.git", f"https://github.com/{FORK}.git")
