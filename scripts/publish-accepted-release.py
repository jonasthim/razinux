#!/usr/bin/env python3
"""Stage and publish a reviewed, exact-source release from a main-branch record."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import tomllib


SCRIPTS = Path(__file__).resolve().parent


def output(*args):
    return subprocess.check_output(args, text=True).strip()


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def unique_fields(pairs):
    result = dict(pairs)
    require(len(result) == len(pairs), 'Release record contains duplicate fields.')
    return result


def read_record():
    record = json.loads(Path('packaging/accepted-release.json').read_text(),
                        object_pairs_hook=unique_fields)
    require(isinstance(record, dict) and record.keys() == {
        'tag', 'source', 'run_id', 'attempt', 'checksums_sha256',
    }, 'Unexpected release record fields.')
    for field, pattern in (
        ('tag', r'v(?:0\.[0-9]+\.[0-9]+-[0-9A-Za-z][0-9A-Za-z.-]*|[1-9][0-9]*\.[0-9]+\.[0-9]+)'),
        ('source', r'[0-9a-f]{40}'),
        ('checksums_sha256', r'[0-9a-f]{64}'),
    ):
        require(isinstance(record[field], str) and re.fullmatch(pattern, record[field]),
                f'Invalid release record field: {field}.')
    require(all(type(record[key]) is int and record[key] > 0 for key in ('run_id', 'attempt')),
            'Run ID and attempt must be positive integers.')
    return record


def source_file(source, path):
    return subprocess.check_output(['git', 'show', f'{source}:{path}'])


def verify_source(record):
    require(os.environ.get('GITHUB_EVENT_NAME') == 'push'
            and os.environ.get('GITHUB_REF') == 'refs/heads/main'
            and os.environ.get('GITHUB_SHA') == output('git', 'rev-parse', 'HEAD'),
            'Run from the pushed main-branch release record.')
    source, tag = record['source'], record['tag']
    subprocess.run(['git', 'merge-base', '--is-ancestor', source, 'HEAD'], check=True)
    metadata = tomllib.loads(source_file(source, 'Cargo.toml').decode())
    require(tag == 'v' + metadata['workspace']['package']['version'],
            'Release record tag differs from the accepted source version.')
    notes = source_file(source, f'docs/releases/{tag}.md')
    require(notes.strip(), 'Accepted source has no release notes.')
    return notes


def verify_assets(directory, record, notes):
    subprocess.run([sys.executable, '-I', SCRIPTS / 'validate-release-assets.py',
                    directory, record['tag'], record['source']], check=True)
    with (directory / 'SHA256SUMS').open('rb') as stream:
        require(hashlib.file_digest(stream, 'sha256').hexdigest() == record['checksums_sha256'],
                'Candidate checksum manifest differs from the reviewed record.')
    require((directory / 'RELEASE_NOTES.md').read_bytes() == notes,
            'Candidate release notes differ from the accepted source.')


def preview(directory, record, repo):
    run_id, attempt = record['run_id'], record['attempt']
    run = json.loads(output('gh', 'api', f'repos/{repo}/actions/runs/{run_id}/attempts/{attempt}'))
    expected = {
        'id': run_id, 'run_attempt': attempt, 'head_sha': record['source'], 'head_branch': 'main',
        'event': 'push', 'conclusion': 'success', 'status': 'completed', 'path': '.github/workflows/ci.yml',
    }
    require(all(run.get(field) == value for field, value in expected.items())
            and run.get('head_repository', {}).get('full_name') == repo,
            'Release record does not identify a successful exact-source main CI attempt.')
    subprocess.run(['gh', 'run', 'download', str(run_id), '--repo', repo,
                    '--name', f'razinux-linux-x86_64-{attempt}', '--dir', directory], check=True)


def publish(directory, record, repo, notes):
    tag = record['tag']
    ref = f'refs/tags/{tag}'
    digest = record['checksums_sha256']
    remote_tag = subprocess.run(['git', 'ls-remote', '--exit-code', 'origin', ref],
                                stdout=subprocess.DEVNULL, check=False)
    if remote_tag.returncode == 2:
        channel = 'prerelease' if '-' in tag else 'stable release'
        annotation = {
            'tag': tag, 'object': record['source'], 'type': 'commit',
            'message': f'Accepted Razinux {channel}\n\nRazinux-Candidate-SHA256: {digest}',
            'tagger': {'name': 'github-actions[bot]',
                       'email': '41898282+github-actions[bot]@users.noreply.github.com'},
        }
        tag_object = subprocess.check_output(
            ['gh', 'api', '--method', 'POST', f'repos/{repo}/git/tags', '--input', '-', '--jq', '.sha'],
            input=json.dumps(annotation), text=True).strip()
        require(re.fullmatch(r'[0-9a-f]{40}', tag_object), 'GitHub did not return an annotated tag SHA.')
        subprocess.run(['gh', 'api', '--method', 'POST', f'repos/{repo}/git/refs',
                        '-f', f'ref={ref}', '-f', f'sha={tag_object}'], check=True)
    else:
        remote_tag.check_returncode()

    # An existing tag can only be reused if its source and accepted bytes match.
    subprocess.run(['git', 'fetch', '--no-tags', 'origin', f'{ref}:{ref}'], check=True)
    actual = output(sys.executable, '-I', SCRIPTS / 'accepted-release-digest.py', tag, record['source'])
    require(actual == digest, 'Remote tag binds a different candidate.')
    with tempfile.TemporaryDirectory(prefix='razinux-release-notes-') as scratch:
        notes_path = Path(scratch) / 'RELEASE_NOTES.md'
        notes_path.write_bytes(notes)
        subprocess.run(['bash', SCRIPTS / 'publish-release.sh', directory, tag, notes_path, digest],
                       check=True, env={**os.environ, 'GH_REPO': repo})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('operation', choices=('preview', 'publish'))
    parser.add_argument('assets', type=Path)
    args = parser.parse_args()
    record = read_record()
    repo = os.environ.get('GITHUB_REPOSITORY', '')
    require(re.fullmatch(r'[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+', repo), 'Invalid GitHub repository.')
    notes = verify_source(record)
    if args.operation == 'preview':
        preview(args.assets, record, repo)
    verify_assets(args.assets, record, notes)
    if args.operation == 'publish':
        publish(args.assets, record, repo, notes)


if __name__ == '__main__':
    main()
