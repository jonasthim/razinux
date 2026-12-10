"""Record an exact native-acceptance schema or verify post-removal file identity."""
import importlib.util
import json
from pathlib import Path
import re
import sys

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location(
    'workspace_state', Path(__file__).with_name('workspace-upgrade-state.py'))
policy = importlib.util.module_from_spec(spec)
spec.loader.exec_module(policy)

mode, database, receipt, *extra = sys.argv[1:]
database, receipt = Path(database), Path(receipt)
current = policy.snapshot(database)
if mode == 'create':
    if len(extra) != 1 or re.fullmatch(r'[1-9][0-9]{0,3}', extra[0]) is None:
        raise ValueError('Declare the expected workspace schema independently')
    if current['schema'] != int(extra[0]):
        raise ValueError('Observed workspace schema differs from the declared schema')
    with receipt.open('x') as output:
        json.dump(current, output, sort_keys=True)
        output.write('\n')
elif mode == 'preserved' and not extra:
    if json.loads(receipt.read_text()) != current:
        raise ValueError('Package removal changed the saved workspace file')
else:
    raise ValueError('Expected create or preserved checkpoint operation')
print('Workspace checkpoint ' + mode + ': ' + json.dumps(current, sort_keys=True))
