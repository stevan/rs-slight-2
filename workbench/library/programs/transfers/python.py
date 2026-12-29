import sys

balances = {'ann': 100, 'bob': 50, 'cy': 0}

def transfer(giver, taker, amount):
    for name in (giver, taker):
        if name not in balances:
            raise ValueError(f'no account {name}')
    if amount <= 0:
        raise ValueError('the amount must be more than 0')
    if balances[giver] < amount:
        raise ValueError(f'{giver} has only {balances[giver]}')
    balances[giver] -= amount
    balances[taker] += amount

for line in sys.stdin.read().splitlines():
    giver, taker, amount = line.split()
    try:
        transfer(giver, taker, int(amount))
        print(f'{line}: done')
    except ValueError as e:
        print(f'{line}: refused, {e}')
for name in sorted(balances):
    print(f'{name} {balances[name]}')
print(f'total {sum(balances.values())}')
