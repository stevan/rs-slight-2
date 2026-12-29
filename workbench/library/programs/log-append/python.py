def log(message):
    with open('visits.log', 'a') as f:
        f.write(message + '\n')

for message in ('start', 'work', 'stop'):
    log(message)
with open('visits.log') as f:
    lines = f.read().splitlines()
for n, line in enumerate(lines, 1):
    print(f'{n}: {line}')
print(f'{len(lines)} lines')
