import re, sys

LINE = re.compile(r'(\S+) \S+ \S+ \[[^]]*\] "\S+ (\S+) [^"]*" (\d+) (\d+|-)$')
statuses, hits, sent, bad = {}, {}, {}, 0
for line in sys.stdin:
    m = LINE.match(line.rstrip('\n'))
    if not m:
        bad += 1
        continue
    _, path, status, size = m.groups()
    statuses[status] = statuses.get(status, 0) + 1
    hits[path] = hits.get(path, 0) + 1
    sent[path] = sent.get(path, 0) + (0 if size == '-' else int(size))
print(f'{sum(hits.values())} requests, {bad} not understood')
for status in sorted(statuses):
    print(f'{status}: {statuses[status]}')
for path in sorted(hits, key=lambda p: (-hits[p], p)):
    print(f'{path:<14}{hits[path]:>3}{sent[path]:>8}')
