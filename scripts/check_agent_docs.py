#!/usr/bin/env python3
import argparse
import re
import subprocess
import sys
from pathlib import Path


def glob_regex(glob: str) -> re.Pattern[str]:
    pattern = ""
    i = 0
    while i < len(glob):
        if glob.startswith("**/", i):
            pattern += "(?:.*/)?"
            i += 3
        elif glob.startswith("**", i):
            pattern += ".*"
            i += 2
        elif glob[i] == "*":
            pattern += "[^/]*"
            i += 1
        elif glob[i] == "?":
            pattern += "[^/]"
            i += 1
        else:
            pattern += re.escape(glob[i])
            i += 1
    return re.compile(pattern)


def matches(path: str, globs: list[re.Pattern[str]]) -> bool:
    return any(g.fullmatch(path) for g in globs)


parser = argparse.ArgumentParser(description="Check that AGENTS.md stays short and .claude/rules/ cover the code")
parser.add_argument("--covered", nargs="+", required=True, help="top-level directories whose files need a rules file")
parser.add_argument("--unruled", nargs="*", default=[], help="globs of files under --covered that need no rules file")
parser.add_argument("--max-agents-lines", type=int, default=200)
args = parser.parse_args()

files = subprocess.run(
    ["git", "ls-files", "--cached", "--others", "--exclude-standard"], capture_output=True, text=True, check=True
).stdout.splitlines()
errors = []

lines = len(Path("AGENTS.md").read_text().splitlines())
if lines > args.max_agents_lines:
    errors.append(
        f"AGENTS.md has {lines} lines, more than {args.max_agents_lines}: move rules for some files into .claude/rules/ or shorten"
    )

rule_globs = []
for rule in sorted(Path(".claude/rules").glob("*.md")):
    front = re.match(r"---\n(.*?)\n---\n", rule.read_text(), re.DOTALL)
    globs = re.findall(r'^\s+- "(.+)"$', front.group(1), re.MULTILINE) if front else []
    if not globs:
        errors.append(f"{rule}: no paths in its front matter")
    for glob in globs:
        regex = glob_regex(glob)
        if not any(regex.fullmatch(f) for f in files):
            errors.append(f"{rule}: {glob} matches no file, fix the path")
        rule_globs.append(regex)

unruled = [glob_regex(g) for g in args.unruled]
errors.extend(
    f"{f}: no .claude/rules/ file covers it, add a glob to the fitting one"
    for f in files
    if f.split("/", 1)[0] in args.covered and not matches(f, rule_globs + unruled)
)

print("\n".join(errors))
sys.exit(1 if errors else 0)
