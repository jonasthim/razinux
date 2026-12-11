"""Exercise the release commands with real Git and an inert GitHub CLI."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


SCRIPTS = Path(__file__).resolve().parents[1]
GITHUB = """#!/usr/bin/env python3
import json, os, pathlib, shutil, subprocess, sys
args = sys.argv[1:]
fixture = pathlib.Path(os.environ['FIXTURE'])
run = json.loads((fixture / 'run.json').read_text())
with (fixture / 'calls').open('a') as log:
    log.write(' '.join(args) + '\\n')
if args == ['api', 'repos/fixture/razinux/actions/runs/42/attempts/2']:
    print(json.dumps(run))
elif args[:2] == ['run', 'download']:
    assert args[2:8] == ['42', '--repo', 'fixture/razinux', '--name', 'razinux-linux-x86_64-2', '--dir']
    shutil.copytree(fixture / 'candidate', args[8])
elif args[:4] == ['api', '--method', 'POST', 'repos/fixture/razinux/git/tags']:
    assert args[4:] == ['--input', '-', '--jq', '.sha']
    data = json.load(sys.stdin)
    assert data['object'] == run['head_sha'] and data['type'] == 'commit'
    assert data['tagger']['name'] == 'github-actions[bot]'
    name = data['tagger']['name']
    email = data['tagger']['email']
    tagged = f"object {data['object']}\\ntype commit\\ntag {data['tag']}\\ntagger {name} <{email}> 0 +0000\\n\\n{data['message']}\\n"
    print(subprocess.check_output(['git', '-C', fixture / 'origin.git', 'mktag'], input=tagged, text=True).strip())
elif args[:4] == ['api', '--method', 'POST', 'repos/fixture/razinux/git/refs']:
    assert args[4:7] == ['-f', 'ref=refs/tags/v0.1.0-alpha.16', '-f']
    subprocess.run(['git', '-C', fixture / 'origin.git', 'update-ref',
                    args[5].removeprefix('ref='), args[7].removeprefix('sha='), '0' * 40], check=True)
elif args[:2] == ['release', 'view']:
    sys.exit(0 if (fixture / 'release.json').exists() else 1)
elif args[:2] == ['release', 'create']:
    assert '--verify-tag' in args and '--prerelease' in args and '--draft' in args
    assert pathlib.Path(args[args.index('--notes-file') + 1]).read_text() == 'Release notes\\n'
    (fixture / 'release.json').write_text('draft')
elif args[:2] == ['release', 'upload']:
    assert (fixture / 'release.json').read_text() == 'draft'
    assert {pathlib.Path(name).name for name in args[3:]} == {p.name for p in (fixture / 'candidate').iterdir()}
elif args[:2] == ['release', 'edit']:
    assert (fixture / 'release.json').read_text() == 'draft' and '--draft=false' in args
    (fixture / 'release.json').write_text('published')
else:
    raise ValueError(args)
"""


class AcceptedRelease(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.repo = self.root / 'checkout'
        self.repo.mkdir()
        self.remote = self.root / 'origin.git'
        self.env = {**os.environ, 'GIT_CONFIG_GLOBAL': '/dev/null', 'GIT_CONFIG_NOSYSTEM': '1'}
        self.env.pop('GIT_DIR', None)
        self.env.pop('GIT_WORK_TREE', None)
        self.git('init', '--bare', str(self.remote))
        self.git('init', '-b', 'main')
        self.git('config', 'user.name', 'Release fixture')
        self.git('config', 'user.email', 'fixture@example.invalid')
        self.git('remote', 'add', 'origin', str(self.remote))
        self.tag = 'v0.1.0-alpha.16'
        self.version = self.tag[1:]
        (self.repo / 'Cargo.toml').write_text(f"[workspace.package]\nversion='{self.version}'\n")
        (self.repo / 'docs/releases').mkdir(parents=True)
        (self.repo / 'docs/releases' / f'{self.tag}.md').write_text('Release notes\n')
        self.git('add', '.')
        self.git('commit', '-m', 'Build source')
        self.source = self.git('rev-parse', 'HEAD')
        self.git('push', 'origin', 'main')
        self.record = {
            'tag': self.tag, 'source': self.source, 'run_id': 42, 'attempt': 2,
            'checksums_sha256': self.candidate(),
        }
        (self.repo / 'packaging').mkdir()
        self.record_file = self.repo / 'packaging/accepted-release.json'
        self.record_file.write_text(json.dumps(self.record))
        self.git('add', '.')
        self.git('commit', '-m', 'Accept the build')
        self.run = {
            'id': 42, 'run_attempt': 2, 'head_sha': self.source, 'head_branch': 'main',
            'event': 'push', 'conclusion': 'success', 'status': 'completed', 'path': '.github/workflows/ci.yml',
            'head_repository': {'full_name': 'fixture/razinux'},
        }
        self.run_file = self.root / 'run.json'
        self.run_file.write_text(json.dumps(self.run))
        mock = self.root / 'gh'
        mock.write_text(GITHUB)
        mock.chmod(0o755)
        self.env.update(PATH=str(self.root) + os.pathsep + os.environ['PATH'],
                        FIXTURE=str(self.root), GITHUB_EVENT_NAME='push', GITHUB_REF='refs/heads/main',
                        GITHUB_SHA=self.git('rev-parse', 'HEAD'), GITHUB_REPOSITORY='fixture/razinux')
        self.env.pop('GH_TOKEN', None)
        self.env.pop('GITHUB_TOKEN', None)
        self.assets = self.root / 'preview'

    def git(self, *args):
        return subprocess.check_output(['git', '-c', 'commit.gpgsign=false', *args], cwd=self.repo,
                                       env=self.env, text=True, stderr=subprocess.PIPE).strip()

    def candidate(self):
        directory = self.root / 'candidate'
        directory.mkdir()
        version = self.version
        companion = f'razinux-appimage-runtime-source-relink-{version}.tar.gz'
        for name in [
            f'razinux-{version}-x86_64-unknown-linux-gnu.tar.gz', f'razinux_{version}_amd64.deb',
            f'razinux-{version.replace("-", "")}-1-x86_64.pkg.tar.zst', f'razinux-{version}-1.x86_64.rpm',
            f'Razinux-{version}-x86_64.AppImage', f'razinux-bin-{version}-aur.tar.gz', companion,
        ]:
            (directory / name).write_bytes(name.encode())
        (directory / 'RELEASE_NOTES.md').write_text('Release notes\n')
        (directory / 'release.json').write_text(json.dumps({
            'revision': self.source, 'version': version, 'target': 'x86_64-unknown-linux-gnu',
            'gui_backend': 'native-interface-inventory', 'demo_backend_available': True,
            'hardware_settings_writes': False, 'full_synapse_compatibility': False,
            'appimage': {'offline_build': True, 'source_relink_artifact': companion,
                         'source_relink_sha256': hashlib.sha256(companion.encode()).hexdigest(),
                         'changed_fuse_relink_proof': {'runtime_source_unchanged': True,
                                                       'all_link_inputs_private': True}},
        }))
        sums = ''.join(hashlib.sha256(file.read_bytes()).hexdigest() + f'  {file.name}\n'
                       for file in sorted(directory.iterdir()))
        (directory / 'SHA256SUMS').write_text(sums)
        return hashlib.sha256(sums.encode()).hexdigest()

    def operation(self, action, error=None):
        result = subprocess.run([sys.executable, '-I', SCRIPTS / 'publish-accepted-release.py',
                                 action, self.assets], cwd=self.repo, env=self.env,
                                text=True, capture_output=True)
        if error is None:
            self.assertEqual(result.returncode, 0, result.stderr)
        else:
            self.assertNotEqual(result.returncode, 0, result.stdout)
            self.assertIn(error, result.stderr)
        return result

    def test_exact_attempt_publishes_annotated_tag_and_refuses_duplicate(self):
        self.operation('preview')
        self.assertEqual(self.git('ls-remote', '--tags', 'origin'), '')
        self.operation('publish')
        self.assertEqual(self.git('rev-parse', self.tag + '^{commit}'), self.source)
        self.assertEqual(self.git('cat-file', '-t', self.tag), 'tag')
        self.assertEqual((self.root / 'release.json').read_text(), 'published')
        self.operation('publish', 'already has a release or draft')
        self.assertEqual((self.root / 'calls').read_text().count('/git/tags'), 1)

    def test_failed_attempt_cannot_download_or_create_tag(self):
        self.run['conclusion'] = 'failure'
        self.run_file.write_text(json.dumps(self.run))
        self.operation('preview', 'successful exact-source main CI attempt')
        self.assertNotIn('run download', (self.root / 'calls').read_text())
        self.assertEqual(self.git('ls-remote', '--tags', 'origin'), '')

    def test_checksum_difference_stops_before_tag_creation(self):
        self.operation('preview')
        self.record['checksums_sha256'] = '0' * 64
        self.record_file.write_text(json.dumps(self.record))
        self.operation('publish', 'Candidate checksum manifest differs')
        self.assertNotIn('/git/tags', (self.root / 'calls').read_text())
        self.assertEqual(self.git('ls-remote', '--tags', 'origin'), '')

    def test_modified_preview_stops_before_tag_creation(self):
        self.operation('preview')
        (self.assets / 'RELEASE_NOTES.md').write_text('Modified notes\n')
        self.operation('publish', 'Asset digest differs')
        self.assertNotIn('/git/tags', (self.root / 'calls').read_text())

    def test_different_tag_is_preserved(self):
        self.operation('preview')
        self.git('tag', self.tag, self.source)
        self.git('push', 'origin', f'refs/tags/{self.tag}')
        self.operation('publish', 'An annotated acceptance tag is required')
        self.assertEqual(self.git('-C', str(self.remote), 'rev-parse', self.tag), self.source)
        self.assertNotIn('/git/tags', (self.root / 'calls').read_text())


if __name__ == '__main__':
    unittest.main()
