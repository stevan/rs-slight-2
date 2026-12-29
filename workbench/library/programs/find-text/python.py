import sys

wanted, found = sys.argv[1], 0
for n, line in enumerate(sys.stdin.read().splitlines(), 1):
    at = line.find(wanted)
    if at >= 0:
        found += 1
        print(f'{n}:{at + 1}: {line}')
print(f'{found} lines have {wanted}')
