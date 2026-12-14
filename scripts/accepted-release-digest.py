"""Read the accepted checksum-manifest digest from this exact annotated tag.

Run from the checked-out release source. This reads local Git only; publication
must separately validate the downloaded asset set and compare its manifest hash.
"""
import re
import subprocess
import sys


def git(*args):
    return subprocess.check_output(['git', *args], text=True).strip()


tag = sys.argv[1]
assert re.fullmatch(r'v(?:0\.[0-9]+\.[0-9]+-[0-9A-Za-z][0-9A-Za-z.-]*|[1-9][0-9]*\.[0-9]+\.[0-9]+)', tag), (
    'Development prerelease or stable release tag required.'
)
ref = 'refs/tags/' + tag
assert git('cat-file', '-t', ref) == 'tag', 'An annotated acceptance tag is required.'
source = sys.argv[2] if len(sys.argv) == 3 else git('rev-parse', 'HEAD')
assert re.fullmatch(r'[0-9a-f]{40}', source), 'Expected a source commit SHA.'
assert git('rev-parse', ref + '^{commit}') == source, 'Tag must identify this exact source.'
annotation = git('cat-file', 'tag', ref).split('\n\n', 1)[1]
fields = [line for line in annotation.splitlines() if line.startswith('Razinux-Candidate-SHA256:')]
assert len(fields) == 1, 'Tag must contain one accepted checksum-manifest digest.'
match = re.fullmatch(r'Razinux-Candidate-SHA256: ([0-9a-f]{64})', fields[0])
assert match, 'Accepted checksum-manifest digest is malformed.'
print(match.group(1))
