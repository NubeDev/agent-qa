"""The runner's own tests: each makes a small git repository and runs bin/check in it."""
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CHECK = Path(__file__).resolve().parent.parent / "bin" / "check"

CONFIG = """
order = ["quick", "full", "deep"]
base = "main"
package_dirs = ["crates/*"]
package_flag = "-p {}"
harden = ["A use case"]

[tiers.quick]
steps = [
  { name = "always", run = "echo quick-ran" },
  { name = "pkg",    run = "echo testing {packages}" },
]
[tiers.full]
steps = [{ name = "whole", run = "echo full-ran" }]
[tiers.deep]
steps = [{ name = "night", run = "echo deep-ran" }]

[[rules]]
paths = ["crates/auth/*"]
min = "full"
why = "sign-in and roles"
"""


class Repo:
    def __init__(self, config=CONFIG):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.email", "t@example.com")
        self.git("config", "user.name", "t")
        self.write("tiers.toml", config)
        self.write("README.md", "x\n")
        self.commit("first")
        self.git("checkout", "-q", "-b", "work")

    def git(self, *args):
        subprocess.run(["git", *args], cwd=self.root, check=True, capture_output=True)

    def write(self, path, text):
        p = self.root / path
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)

    def commit(self, msg):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", msg)

    def check(self, *args):
        p = subprocess.run([sys.executable, str(CHECK), *args], cwd=self.root, capture_output=True, text=True)
        return p.returncode, p.stdout + p.stderr


class Tiers(unittest.TestCase):
    def repo(self, *args):
        r = Repo(*args)
        self.addCleanup(r.tmp.cleanup)
        return r

    def test_a_doc_change_runs_quick_and_names_what_was_not_run(self):
        r = self.repo()
        r.write("docs/a.md", "a\n")
        r.commit("doc")
        code, out = r.check()
        self.assertEqual(code, 0, out)
        self.assertIn("quick-ran", out)
        self.assertNotIn("full-ran", out)
        self.assertRegex(out, r"check: quick green on [0-9a-f]+ \(minimum quick; not run: full, deep\)")

    def test_a_risky_path_raises_the_minimum_and_a_lower_tier_is_refused(self):
        r = self.repo()
        r.write("crates/auth/src/lib.rs", "// x\n")
        r.commit("auth")
        code, out = r.check("--quick")
        self.assertEqual(code, 2, out)
        self.assertIn("below the minimum tier for this change, full", out)
        self.assertIn("crates/auth/src/lib.rs (sign-in and roles)", out)
        self.assertNotIn("quick-ran", out)

    def test_with_no_tier_a_risky_path_runs_full_which_includes_quick(self):
        r = self.repo()
        r.write("crates/auth/src/lib.rs", "// x\n")
        r.commit("auth")
        code, out = r.check()
        self.assertEqual(code, 0, out)
        self.assertIn("quick-ran", out)
        self.assertIn("full-ran", out)
        self.assertNotIn("deep-ran", out)
        self.assertIn("full green", out)

    def test_a_higher_tier_than_the_minimum_is_allowed(self):
        r = self.repo()
        r.write("docs/a.md", "a\n")
        r.commit("doc")
        code, out = r.check("--deep")
        self.assertEqual(code, 0, out)
        self.assertIn("deep-ran", out)
        self.assertIn("not run: nothing", out)

    def test_an_uncommitted_risky_change_counts(self):
        r = self.repo()
        r.write("crates/auth/new.rs", "// untracked\n")
        code, out = r.check("--min-only")
        self.assertEqual(code, 0, out)
        self.assertTrue(out.startswith("full:"), out)

    def test_packages_are_filled_from_the_changed_paths(self):
        r = self.repo()
        r.write("crates/store/src/lib.rs", "// x\n")
        r.write("crates/net/src/lib.rs", "// x\n")
        r.commit("two crates")
        code, out = r.check()
        self.assertEqual(code, 0, out)
        self.assertIn("testing -p net -p store", out)

    def test_a_packages_step_is_skipped_when_no_package_changed(self):
        r = self.repo()
        r.write("docs/a.md", "a\n")
        r.commit("doc")
        code, out = r.check()
        self.assertEqual(code, 0, out)
        self.assertIn("pkg: skipped, no package changed", out)

    def test_a_failing_step_is_red_and_later_steps_still_run(self):
        r = self.repo(CONFIG.replace('run = "echo quick-ran"', 'run = "exit 3"'))
        r.write("crates/store/src/lib.rs", "// x\n")
        r.commit("c")
        code, out = r.check()
        self.assertEqual(code, 1, out)
        self.assertIn("FAILED (exit 3", out)
        self.assertIn("testing -p store", out)
        self.assertIn("quick RED", out)
        self.assertIn("always failed", out)

    def test_fail_fast_stops_at_the_first_failure(self):
        r = self.repo(CONFIG.replace('run = "echo quick-ran"', 'run = "exit 3"'))
        r.write("crates/store/src/lib.rs", "// x\n")
        r.commit("c")
        code, out = r.check("--fail-fast")
        self.assertEqual(code, 1, out)
        self.assertNotIn("testing -p store", out)

    def test_clean_refuses_uncommitted_changes(self):
        r = self.repo()
        r.write("docs/a.md", "a\n")
        code, out = r.check("--clean")
        self.assertEqual(code, 2, out)
        self.assertIn("uncommitted changes", out)

    def test_a_dirty_tree_is_said_in_the_result(self):
        r = self.repo()
        r.write("docs/a.md", "a\n")
        code, out = r.check()
        self.assertEqual(code, 0, out)
        self.assertIn("+ uncommitted changes", out)

    def test_dry_run_runs_nothing(self):
        r = self.repo()
        r.write("docs/a.md", "a\n")
        r.commit("doc")
        code, out = r.check("--dry-run")
        self.assertEqual(code, 0, out)
        self.assertIn("echo quick-ran", out)
        self.assertNotIn("\nquick-ran", out)
        self.assertIn("dry run of quick", out)

    def test_the_harden_body_lists_what_was_not_run(self):
        r = self.repo()
        r.write("docs/a.md", "a\n")
        r.commit("doc")
        code, out = r.check("--harden-body")
        self.assertEqual(code, 0, out)
        self.assertIn("- [ ] `full`: whole (`echo full-ran`)", out)
        self.assertIn("- [ ] `deep`: night (`echo deep-ran`)", out)
        self.assertIn("- [ ] A use case", out)

    def test_an_unknown_tier_is_refused(self):
        r = self.repo()
        code, out = r.check("--medium")
        self.assertEqual(code, 2, out)
        self.assertIn("--medium is not a tier", out)

    def test_a_tier_with_no_steps_to_run_is_not_a_green(self):
        r = self.repo(CONFIG.replace('  { name = "always", run = "echo quick-ran" },\n', ""))
        r.write("docs/a.md", "a\n")
        r.commit("doc")
        code, out = r.check()
        self.assertEqual(code, 1, out)
        self.assertIn("ran no steps", out)

    def test_a_missing_config_says_what_to_do(self):
        r = self.repo()
        (r.root / "tiers.toml").unlink()
        r.commit("no config")
        code, out = r.check()
        self.assertEqual(code, 2, out)
        self.assertIn("copy tiers.example.toml", out)


if __name__ == "__main__":
    unittest.main()
