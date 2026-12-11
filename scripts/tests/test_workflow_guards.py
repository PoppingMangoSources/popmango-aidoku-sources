import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

SCRIPTS = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('scope', SCRIPTS / 'check-upstream-scope.py')
scope = importlib.util.module_from_spec(spec)
spec.loader.exec_module(scope)


class ScopeTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.repo = Path(self.temp.name)
        self.git('init', '-q', '-b', 'main')
        self.git('config', 'user.name', 'Guard tests')
        self.git('config', 'user.email', 'guard@example.invalid')
        (self.repo / 'README.md').write_text('upstream\n')
        self.commit('upstream')
        self.base = self.git('rev-parse', 'HEAD')
        self.source = self.repo / 'sources/en.example'
        (self.source / 'res').mkdir(parents=True)
        self.metadata(1)
        (self.source / 'src').mkdir()
        (self.source / 'src/lib.rs').write_text('source\n')
        self.commit('source')

    def git(self, *args):
        return subprocess.check_output(['git', '-C', str(self.repo), *args], stderr=subprocess.PIPE, text=True).strip()

    def commit(self, message):
        self.git('add', '-A')
        self.git('commit', '-qm', message)

    def metadata(self, version):
        (self.source / 'res/source.json').write_text(json.dumps({'info': {'id': 'en.example', 'version': version}}) + '\n')

    def inspect(self):
        return scope.inspect(self.repo, self.base, 'HEAD', 'en.example')['errors']

    def test_requested_iken_branch_maps_to_template(self):
        self.assertEqual(scope.template_for_branch("fix-iken"), "iken")
        self.assertEqual(scope.template_for_branch("fix-ken"), "obsidian")
        self.assertEqual(scope.template_for_branch("fix-vine"), "vinetheme")
        self.assertEqual(scope.template_for_branch("fix-madara"), "madara")
        self.assertIsNone(scope.template_for_branch("fix-other"))

    def test_template_hook_checks_the_submission_checkout(self):
        hook = (SCRIPTS.parent / '.githooks/pre-push').read_text()
        block = hook.split('        source_checks=', 1)[1].split('        if git diff', 1)[0]
        block = 'source_checks=' + block
        with tempfile.TemporaryDirectory() as directory:
            folder = Path(directory)
            executable = folder / 'python3'
            executable.write_text('#!/bin/sh\nprintf "%s\\n" "$@"\n')
            executable.chmod(0o755)
            for template, multi_update, expected in [('iken', '', True), ('', '1', True), ('', '', False)]:
                output = subprocess.check_output(['bash', '-euo', 'pipefail', '-c', block],
                    env={**os.environ, 'PATH': str(folder) + ':' + os.environ['PATH'],
                         'root': '/submission', 'tooling': '/fork', 'base': 'canonical',
                         'template': template, 'multi_update': multi_update,
                         'branch': 'fix-iken' if template else ('update-urls' if multi_update else 'main')}, text=True)
                args = output.splitlines()
                self.assertEqual(args[:5], ['/fork/scripts/check-sources.py', '--repo', '/submission', '--base', 'canonical'])
                self.assertEqual('--upstream' in args, expected)

    def test_clean_submission(self):
        self.assertEqual(self.inspect(), [])

    def test_fork_base_is_rejected(self):
        (self.repo / 'README.md').write_text('fork branding\n')
        self.commit('fork')
        self.assertTrue(any('README.md' in e for e in self.inspect()))

    def test_reverted_foreign_change_still_fails(self):
        original = (self.repo / 'README.md').read_text()
        (self.repo / 'README.md').write_text('foreign\n')
        self.commit('foreign')
        (self.repo / 'README.md').write_text(original)
        self.commit('revert')
        self.assertTrue(any('README.md' in e for e in self.inspect()))

    def test_rename_cannot_hide_foreign_deletion(self):
        (self.repo / 'README.md').rename(self.source / 'src/copied.rs')
        self.commit('rename')
        self.assertTrue(any('README.md' in e for e in self.inspect()))

    def test_new_source_version(self):
        self.metadata(3)
        self.commit('fork version')
        self.assertIn('a new upstream source must start at version 1', self.inspect())

    def test_legacy_migrated_source_version(self):
        self.git('reset', '--hard', self.base)
        pill = self.repo / 'sources/en.mangapill'
        (pill / 'res').mkdir(parents=True, exist_ok=True)
        (pill / 'src').mkdir(exist_ok=True)
        (pill / 'src/lib.rs').write_text('source\n')
        (pill / 'res/source.json').write_text(json.dumps({'info': {'id': 'en.mangapill', 'version': 1}}) + '\n')
        self.commit('wrong legacy version')
        self.assertIn('a new upstream source must start at version 3', scope.inspect(self.repo, self.base, 'HEAD', 'en.mangapill')['errors'])
        (pill / 'res/source.json').write_text(json.dumps({'info': {'id': 'en.mangapill', 'version': 3}}) + '\n')
        self.commit('legacy + 1 version')
        self.assertEqual(scope.inspect(self.repo, self.base, 'HEAD', 'en.mangapill')['errors'], [])

    def test_update_and_review_version(self):
        self.base = self.git('rev-parse', 'HEAD')
        self.metadata(2)
        self.commit('update')
        (self.source / 'src/lib.rs').write_text('review fix\n')
        self.commit('review')
        self.assertEqual(self.inspect(), [])
        self.metadata(3)
        self.commit('unnecessary bump')
        self.assertTrue(any('version 2' in e for e in self.inspect()))

    def test_fork_breaking_version_starts_at_the_submission(self):
        self.base = self.git('rev-parse', 'HEAD')
        path = self.source / 'res/source.json'
        for breaking, fails in [(41, True), (2, False)]:
            path.write_text(json.dumps({'info': {'id': 'en.example', 'version': 2},
                                        'config': {'breakingChangeVersion': breaking}}) + '\n')
            self.commit(f'breaking {breaking}')
            self.assertEqual(any('breakingChangeVersion 41' in e for e in self.inspect()), fails)

    def test_squash_merged_branch_is_not_a_pending_update(self):
        head = self.git('rev-parse', 'HEAD')
        self.git('checkout', '-qb', 'upstream-squash', self.base)
        self.git('checkout', head, '--', 'sources/en.example')
        self.commit('squashed source')
        self.base = self.git('rev-parse', 'HEAD')
        self.git('checkout', '--detach', head)
        self.assertEqual(self.inspect(), [])

    def test_bad_metadata_retains_commit_for_failure_status(self):
        (self.source / 'res/source.json').write_text('broken json')
        self.commit('broken metadata')
        result = subprocess.run(['python3', str(SCRIPTS / 'check-upstream-scope.py'), '--repo', str(self.repo), '--base', self.base, '--source', 'en.example', '--json'], text=True, capture_output=True)
        self.assertEqual(result.returncode, 1)
        report = json.loads(result.stdout)[0]
        self.assertEqual(report['sha'], self.git('rev-parse', 'HEAD'))
        self.assertTrue(report['errors'])

    def test_exporter_refuses_publishing_and_other_source_destinations(self):
        for branch in ['main', 'gh-pages', 'dead-sources', 'feat/en.other']:
            result = subprocess.run(['bash', str(SCRIPTS / 'pr-branch.sh'), 'en.example', '--branch', branch, '--rebuild', '--push'], cwd=self.repo, text=True, capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('Destination must be a recognized submission branch', result.stderr)

    def test_template_submission_needs_a_body_per_commit(self):
        result = subprocess.run(['bash', str(SCRIPTS / 'pr-branch.sh'), '--template', 'example', 'en.example', '--body', 'template only'], cwd=self.repo, text=True, capture_output=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('one --body for the template and one per source', result.stderr)

    def test_standard_test_dependencies_are_preserved(self):
        path = self.source / 'Cargo.toml'
        path.write_text('[dev-dependencies]\naidoku = {version="0.3", features=["test"]}\naidoku-test = "1"\n')
        self.commit('upstream test scaffold')
        self.base = self.git('rev-parse', 'HEAD')
        path.write_text('[dev-dependencies]\naidoku = {version="0.3", features=["test"]}\n')
        self.metadata(2)
        self.commit('remove unused scaffold')
        self.assertTrue(any("standard 'aidoku-test' test dependency" in error for error in self.inspect()))
        path.write_text('[dev-dependencies]\naidoku = {version="0.3", features=["test"]}\naidoku-test = "1"\n')
        self.commit('restore scaffold')
        self.assertEqual(self.inspect(), [])

    def test_generated_package(self):
        (self.source / 'package.aix').write_text('generated')
        self.commit('artifact')
        self.assertTrue(any('generated' in e for e in self.inspect()))

    def test_missing_history_fails(self):
        with self.assertRaises(subprocess.CalledProcessError):
            scope.inspect(self.repo, 'missing-upstream', 'HEAD', 'en.example')

    def test_branch_routing(self):
        self.assertEqual(scope.source_for_branch('feat/en.example'), 'en.example')
        self.assertEqual(scope.source_for_branch('fix/kagane-chapter-fetch'), 'multi.kagane')
        self.assertEqual(scope.source_for_branch('fix-eternal'), 'es.eternalmangas')
        self.assertEqual(scope.source_for_branch('feat/kagane-update-mirrors'), 'multi.kagane')
        self.assertEqual(scope.source_for_branch('feat/xcomic-update-mirrors'), 'multi.xcomic')
        self.assertEqual(scope.source_for_branch('feat/aquamanga-update-domain'), 'en.aquamanga')
        self.assertEqual(scope.source_for_branch('fix-flame-titles'), 'en.flamecomics')
        self.assertEqual(scope.source_for_branch('fix-siren-domain'), 'en.sirenscans')
        self.assertIsNone(scope.source_for_branch('chore/en.example-before-rebuild-12345678'))
        self.assertIsNone(scope.source_for_branch('feat/keyoapp-template'))
        self.assertEqual(scope.template_for_branch('feat/keyoapp-template'), 'keyoapp')
        self.assertIsNone(scope.template_for_branch('feat/en.example'))
        self.assertIsNone(scope.template_for_branch('chore/keyoapp-template'))
        self.assertEqual(scope.template_for_branch('fix/keyoapp'), 'keyoapp')
        self.assertIsNone(scope.template_for_branch('fix/en.example'))
        self.assertIsNone(scope.source_for_branch('fix/keyoapp'))
        self.assertTrue(scope.removal_for_branch('remove-dead-sources'))
        self.assertTrue(scope.removal_for_branch('chore/remove-en.example'))
        self.assertFalse(scope.removal_for_branch('main'))
        self.assertFalse(scope.removal_for_branch('dead-sources'))
        self.assertTrue(scope.multi_source_for_branch('update-urls'))
        self.assertFalse(scope.multi_source_for_branch('main'))

    def test_removal_branch_allows_only_complete_source_deletions(self):
        upstream = self.git('rev-parse', 'HEAD')
        self.git('rm', 'sources/en.example/src/lib.rs')
        self.commit('partial delete')
        partial = scope.inspect_removal(self.repo, upstream, 'HEAD')
        self.assertTrue(any('partially deleted' in e for e in partial['errors']))
        self.git('rm', '-r', 'sources/en.example')
        self.commit('complete delete')
        clean = scope.inspect_removal(self.repo, upstream, 'HEAD')
        self.assertEqual(clean['errors'], [])
        (self.repo / 'README.md').write_text('fork edit\n')
        self.commit('touch readme')
        dirty = scope.inspect_removal(self.repo, upstream, 'HEAD')
        self.assertTrue(any('only deletions under sources/<id>/ are allowed' in e for e in dirty['errors']))

    def test_multi_source_update_branch_validates_all_changed_sources(self):
        second = self.repo / 'sources/id.other'
        (second / 'res').mkdir(parents=True)
        (second / 'src').mkdir()
        (second / 'res/source.json').write_text(json.dumps({'info': {'id': 'id.other', 'version': 7}}) + '\n')
        (second / 'src/lib.rs').write_text('before\n')
        self.commit('second upstream source')
        upstream = self.git('rev-parse', 'HEAD')
        self.metadata(2)
        (self.source / 'src/lib.rs').write_text('updated\n')
        self.commit('update first')
        (second / 'res/source.json').write_text(json.dumps({'info': {'id': 'id.other', 'version': 8}}) + '\n')
        (second / 'src/lib.rs').write_text('after\n')
        self.commit('update second')
        clean = scope.inspect_multi_update(self.repo, upstream, 'HEAD')
        self.assertEqual(clean['errors'], [])
        (second / 'res/source.json').write_text(json.dumps({'info': {'id': 'id.other', 'version': 7}}) + '\n')
        self.commit('drop bump')
        unbumped = scope.inspect_multi_update(self.repo, upstream, 'HEAD')
        self.assertTrue(any('id.other' in e and 'version 8' in e for e in unbumped['errors']))
        brand_new = self.repo / 'sources/en.new'
        (brand_new / 'res').mkdir(parents=True)
        (brand_new / 'res/source.json').write_text(json.dumps({'info': {'id': 'en.new', 'version': 1}}) + '\n')
        self.commit('add new source')
        added = scope.inspect_multi_update(self.repo, upstream, 'HEAD')
        self.assertTrue(any('en.new is not upstream' in e for e in added['errors']))

    def test_template_branch_is_scoped_through_its_consumer(self):
        self.new_template_consumer(1)
        source = scope.template_source(self.repo, self.base, 'HEAD', 'theme')
        self.assertEqual(source, 'en.example')
        self.assertEqual(scope.inspect(self.repo, self.base, 'HEAD', source)['errors'], [])

    def test_template_branch_without_a_consumer_has_no_source(self):
        (self.repo / 'templates/theme/src').mkdir(parents=True)
        (self.repo / 'templates/theme/src/lib.rs').write_text('template\n')
        self.commit('template alone')
        self.assertIsNone(scope.template_source(self.repo, self.base, 'HEAD', 'theme'))

    def test_new_template_changes_stay_in_first_commit(self):
        self.git('reset', '--hard', self.base)
        template = self.repo / 'templates/theme'
        (template / 'src').mkdir(parents=True)
        (template / 'Cargo.toml').write_text('[package]\nname="theme"\n')
        (template / 'src/lib.rs').write_text('template\n')
        self.commit('add template')
        (self.source / 'res').mkdir(parents=True)
        self.metadata(1)
        (self.source / 'Cargo.toml').write_text('[dependencies]\ntheme={path="../../templates/theme"}\n')
        self.commit('add consumer')
        def inspect():
            return scope.inspect(self.repo, self.base, 'HEAD', 'en.example', 'feat/theme-template')['errors']
        self.assertEqual(inspect(), [])
        (template / 'src/lib.rs').write_text('reader fix\n')
        (self.source / 'src').mkdir()
        (self.source / 'src/lib.rs').write_text('consumer\n')
        self.commit('template fix in consumer commit')
        self.assertTrue(any('first template commit' in error for error in inspect()))

    def test_new_template_review_fix_commit_may_change_template(self):
        self.git('reset', '--hard', self.base)
        template = self.repo / 'templates/theme'
        (template / 'src').mkdir(parents=True)
        (template / 'Cargo.toml').write_text('[package]\nname="theme"\n')
        (template / 'src/lib.rs').write_text('template\n')
        self.commit('feat: add theme template')
        (self.source / 'res').mkdir(parents=True)
        self.metadata(1)
        (self.source / 'Cargo.toml').write_text('[dependencies]\ntheme={path="../../templates/theme"}\n')
        self.commit('feat: add en.example')
        def inspect():
            return scope.inspect(self.repo, self.base, 'HEAD', 'en.example', 'feat/theme-template')['errors']
        (template / 'src/lib.rs').write_text('review fix\n')
        self.commit('fix(theme): address review feedback')
        self.assertEqual(inspect(), [])
        (self.source / 'src').mkdir()
        (self.source / 'src/lib.rs').write_text('consumer\n')
        self.commit('feat: add en.example parts')
        self.assertTrue(any('first template commit' in error for error in inspect()))

    def test_new_template_first_commit_cannot_include_consumer(self):
        self.git('reset', '--hard', self.base)
        template = self.repo / 'templates/theme'
        (template / 'src').mkdir(parents=True)
        (template / 'Cargo.toml').write_text('[package]\nname="theme"\n')
        (template / 'src/lib.rs').write_text('template\n')
        (self.source / 'res').mkdir(parents=True)
        self.metadata(1)
        (self.source / 'Cargo.toml').write_text('[dependencies]\ntheme={path="../../templates/theme"}\n')
        self.commit('template and consumer together')
        errors = scope.inspect(self.repo, self.base, 'HEAD', 'en.example', 'feat/theme-template')['errors']
        self.assertTrue(any('first template commit' in error for error in errors))

    def test_existing_template_update_can_have_later_template_fixes(self):
        self.template_consumer(3)
        (self.repo / 'templates/theme/src/lib.rs').write_text('review fix\n')
        self.commit('template review fix')
        errors = scope.inspect(self.repo, self.base, 'HEAD', 'en.example', 'feat/theme-template')['errors']
        self.assertEqual(errors, [])

    def test_other_source(self):
        other = self.repo / 'sources/en.other'
        other.mkdir()
        (other / 'Cargo.toml').write_text('foreign')
        self.commit('another source')
        self.assertTrue(any('en.other' in e for e in self.inspect()))

    def template_consumer(self, consumer_version):
        uses = 'theme = { path = "../../templates/theme" }\n'
        (self.repo / 'templates/theme/src').mkdir(parents=True)
        (self.repo / 'templates/theme/src/lib.rs').write_text('template\n')
        other = self.repo / 'sources/en.other'
        (other / 'res').mkdir(parents=True)
        (other / 'Cargo.toml').write_text(uses)
        (other / 'res/source.json').write_text(json.dumps({'info': {'id': 'en.other', 'version': 2}}) + '\n')
        self.commit('upstream template and consumer')
        self.base = self.git('rev-parse', 'HEAD')
        (self.source / 'Cargo.toml').write_text(uses)
        (self.repo / 'templates/theme/src/lib.rs').write_text('shared feature\n')
        (other / 'res/filters.json').write_text('[]\n')
        (other / 'res/source.json').write_text(json.dumps({'info': {'id': 'en.other', 'version': consumer_version}}) + '\n')
        self.metadata(2)
        self.commit('template change')

    def test_template_change_with_bumped_consumer(self):
        self.template_consumer(3)
        self.assertEqual(self.inspect(), [])

    def test_template_consumer_must_be_bumped(self):
        self.template_consumer(2)
        self.assertTrue(any('en.other' in e and 'version 3' in e for e in self.inspect()))

    def test_consumer_lock_sync_needs_no_version_bump(self):
        self.template_consumer(2)
        self.git('rm', 'sources/en.other/res/filters.json')
        (self.repo / 'sources/en.other/Cargo.lock').write_text('dependency synchronization\n')
        self.commit('synchronize consumer lockfile')
        self.assertEqual(self.inspect(), [])

    def test_unfixed_consumer_raises_only_its_minimum_app_version(self):
        self.template_consumer(2)
        self.git('rm', 'sources/en.other/res/filters.json')
        info = {'info': {'id': 'en.other', 'version': 2, 'minAppVersion': '0.8.3'}}
        (self.repo / 'sources/en.other/res/source.json').write_text(json.dumps(info) + '\n')
        self.commit('declare the template app version')
        self.assertEqual(self.inspect(), [])

    def test_unbumped_consumer_cannot_change_other_metadata(self):
        self.template_consumer(2)
        self.git('rm', 'sources/en.other/res/filters.json')
        info = {'info': {'id': 'en.other', 'version': 2, 'name': 'Renamed'}}
        (self.repo / 'sources/en.other/res/source.json').write_text(json.dumps(info) + '\n')
        self.commit('rename without a bump')
        self.assertTrue(any('en.other' in e and 'version 3' in e for e in self.inspect()))

    def test_source_push_checks_all_changed_template_consumers(self):
        hook = (SCRIPTS.parent / '.githooks/pre-push').read_text()
        branch = hook.split('    if [ -n "$source" ]; then', 1)[1].split('    else', 1)[0]
        self.assertIn('--upstream --base refs/remotes/upstream/main', branch)
        self.assertNotIn('--upstream "$source"', branch)

    def test_push_refuses_an_uncommitted_readme(self):
        hook = (SCRIPTS.parent / '.githooks/pre-push').read_text()
        guard = next(line for line in hook.splitlines() if 'git status --porcelain' in line)
        self.assertIn('README.md', guard)
        self.assertIn('sources templates', guard)

    def test_independent_former_consumer_needs_a_separate_submission(self):
        self.template_consumer(3)
        (self.repo / 'sources/en.other/Cargo.toml').write_text('independent parser\n')
        self.commit('migration')
        self.assertTrue(any('outside' in error for error in self.inspect()))

    def test_independent_primary_source_can_leave_a_template(self):
        path = self.source / 'Cargo.toml'
        path.write_text('[dependencies]\ntheme = {path="../../templates/theme"}\n')
        self.commit('upstream consumer')
        self.base = self.git('rev-parse', 'HEAD')
        path.write_text('[dependencies]\n')
        self.metadata(2)
        self.commit('independent migration')
        self.assertEqual(self.inspect(), [])

    def new_template_consumer(self, consumer_version, change_template=True):
        uses = 'theme = { path = "../../templates/theme" }\n'
        (self.repo / 'templates/theme/src').mkdir(parents=True)
        (self.repo / 'templates/theme/src/lib.rs').write_text('template\n')
        self.commit('upstream template')
        self.base = self.git('rev-parse', 'HEAD')
        (self.source / 'Cargo.toml').write_text(uses)
        if change_template:
            (self.repo / 'templates/theme/src/lib.rs').write_text('shared feature\n')
        other = self.repo / 'sources/en.other'
        (other / 'res').mkdir(parents=True)
        (other / 'Cargo.toml').write_text(uses)
        (other / 'res/source.json').write_text(json.dumps({'info': {'id': 'en.other', 'version': consumer_version}}) + '\n')
        self.metadata(2)
        self.commit('template change with a new consumer')

    def test_new_consumer_rides_with_template_change(self):
        self.new_template_consumer(1)
        self.assertEqual(self.inspect(), [])

    def test_new_consumer_starts_at_version_one(self):
        self.new_template_consumer(2)
        self.assertTrue(any('en.other' in e and 'version 1' in e for e in self.inspect()))

    def test_new_consumer_needs_a_template_change(self):
        self.new_template_consumer(1, change_template=False)
        self.assertTrue(any('en.other' in e and 'not upstream' in e for e in self.inspect()))

    def test_unrelated_template(self):
        (self.repo / 'templates/other/src').mkdir(parents=True)
        (self.repo / 'templates/other/src/lib.rs').write_text('unrelated\n')
        self.commit('unrelated template')
        self.assertTrue(any('templates/other' in e for e in self.inspect()))


class VerificationTests(unittest.TestCase):
    def test_clippy_exit_status_blocks_packaging_even_without_diagnostics(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / 'source'
            source.mkdir()
            (source / 'Cargo.toml').write_text('test')
            bin_dir = root / 'bin'
            bin_dir.mkdir()
            cargo = bin_dir / 'cargo'
            cargo.write_text('#!/bin/sh\ncase "$1" in clippy) exit 42 ;; esac\n')
            cargo.chmod(0o755)
            aidoku = bin_dir / 'aidoku'
            aidoku.write_text('#!/bin/sh\ntouch "' + str(root / 'package-was-called') + '"\n')
            aidoku.chmod(0o755)
            result = subprocess.run(['bash', str(SCRIPTS / 'verify-source.sh'), str(source)], env={**os.environ, 'PATH': str(bin_dir) + ':' + os.environ['PATH']}, capture_output=True)
            self.assertEqual(result.returncode, 42)
            self.assertFalse((root / 'package-was-called').exists())

    def test_cargo_in_an_upstream_worktree_uses_the_pinned_toolchain(self):
        # An upstream worktree has no rust-toolchain.toml; formatting there with the default
        # toolchain passed locally and failed upstream CI's pinned rustfmt.
        channel = next(line.split('"')[1] for line in (SCRIPTS.parent / 'rust-toolchain.toml').read_text().splitlines() if line.startswith('channel'))
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / 'source'
            source.mkdir()
            (source / 'Cargo.toml').write_text('test')
            bin_dir = root / 'bin'
            bin_dir.mkdir()
            cargo = bin_dir / 'cargo'
            cargo.write_text('#!/bin/sh\necho "$RUSTUP_TOOLCHAIN" > "' + str(root / 'toolchain') + '"\nexit 3\n')
            cargo.chmod(0o755)
            env = {key: value for key, value in os.environ.items() if key != 'RUSTUP_TOOLCHAIN'}
            subprocess.run(['bash', str(SCRIPTS / 'verify-source.sh'), str(source)], env={**env, 'PATH': str(bin_dir) + ':' + env['PATH']}, capture_output=True)
            self.assertEqual((root / 'toolchain').read_text().strip(), channel)
        for script in ('scripts/template-branch.sh', '.githooks/pre-push'):
            self.assertIn('scripts/toolchain.sh"', (SCRIPTS.parent / script).read_text(), script)

    def test_clippy_annotations_and_summary_count_messages_once(self):
        if not shutil.which('jq'):
            self.skipTest('jq unavailable')
        message = {'reason': 'compiler-message', 'message': {'level': 'warning', 'message': 'value, title: percent%', 'rendered': 'line one\nline two', 'spans': [{'is_primary': True, 'file_name': 'src/lib.rs', 'line_start': 2, 'line_end': 2, 'column_start': 1, 'column_end': 2}, {'is_primary': False, 'file_name': 'src/lib.rs'}]}}
        body = json.dumps(message) + '\n'
        annotations = subprocess.check_output(['jq', '--arg', 'WORKING_DIRECTORY', 'sources/en.example', '-rsf', str(SCRIPTS.parent / '.github/workflows/supporting/annotations.jq')], input=body, text=True)
        self.assertEqual(annotations.count('::warning'), 1)
        self.assertIn('value%2C title%3A percent%25', annotations)
        self.assertIn('line one%0Aline two', annotations)
        summary = subprocess.check_output(['jq', '--arg', 'RUSTC_VERSION', 'rustc test', '--arg', 'CARGO_VERSION', 'cargo test', '--arg', 'CLIPPY_VERSION', 'clippy test', '-rsf', str(SCRIPTS.parent / '.github/workflows/supporting/summary.jq')], input=body, text=True)
        self.assertIn('| warning | 1 |', summary)
        self.assertIn('| error | 0 |', summary)

    def test_mirror_drift_and_extra_files_fail(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / 'scripts').mkdir()
            shutil.copy(SCRIPTS / 'sync-agent-docs.py', root / 'scripts')
            (root / '.claude/skills/aidoku-source').mkdir(parents=True)
            (root / '.claude/skills/aidoku-source/SKILL.md').write_text('skill\n')
            (root / 'docs').mkdir()
            (root / 'docs/AGENTS.md').write_text('wiki rules\n')
            for name in ('docs-sync', 'docs-lint', 'docs-query', 'docs-status'):
                folder = root / '.claude/skills' / name
                folder.mkdir()
                (folder / 'SKILL.md').write_text('workflow\n')
            (root / 'AGENTS.md').write_text('.claude/skills/aidoku-source/SKILL.md\n.agents/skills/aidoku-source/SKILL.md\n')
            command = ['python3', str(root / 'scripts/sync-agent-docs.py')]
            subprocess.run(command, check=True, capture_output=True)
            self.assertEqual(subprocess.run(command + ['--check'], capture_output=True).returncode, 0)
            (root / '.agents/skills/extra').write_text('drift')
            self.assertNotEqual(subprocess.run(command + ['--check'], capture_output=True).returncode, 0)
            subprocess.run(command, check=True, capture_output=True)
            (root / 'CLAUDE.md').write_text('drift')
            self.assertNotEqual(subprocess.run(command + ['--check'], capture_output=True).returncode, 0)


if __name__ == '__main__':
    unittest.main()
