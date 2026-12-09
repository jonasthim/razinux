"""Pure state checks shared by disposable native upgrade acceptance."""
import hashlib
import sqlite3
from contextlib import closing


def snapshot(path):
    with closing(sqlite3.connect(path.resolve().as_uri() + '?mode=ro', uri=True)) as db:
        schema = db.execute('PRAGMA user_version').fetchone()[0]
        row = db.execute('SELECT generation, document FROM workspace_snapshot WHERE singleton=1').fetchone()
    if row is None:
        raise LookupError('Saved workspace is not seeded yet')
    return {'schema': schema, 'generation': row[0],
            'document_sha256': hashlib.sha256(row[1].encode()).hexdigest(),
            'database_sha256': hashlib.sha256(path.read_bytes()).hexdigest()}


def verify_supported(saved, current):
    # Supported upgrades preserve intent, without requiring identical SQLite
    # page layout. Refused formats below require the whole file unchanged.
    for field in ('schema', 'generation', 'document_sha256'):
        if saved[field] != current[field]:
            raise ValueError('Package upgrade changed saved workspace intent')


def verify_unsupported(saved, current, returncode, stderr, expected_schema, *, stdout, status):
    if type(expected_schema) is not int or expected_schema < 1:
        raise ValueError('Explicit unsupported old schema required')
    if saved.get('schema') != expected_schema:
        raise ValueError('Old workspace schema differs from the declared boundary')
    if current != saved:
        raise ValueError('Unsupported workspace was changed')
    reason = f'Session service: Unsupported workspace schema {expected_schema}; the file was preserved\n'
    if returncode != 1 or stdout != '' or stderr != reason:
        raise ValueError('Expected explicit preserved-schema failure was not observed')
    if status != {'returncode': 1, 'stdout': '', 'stderr': 'Session service: No such file or directory (os error 2)\n'}:
        raise ValueError('Expected absent resident endpoint was not observed')
