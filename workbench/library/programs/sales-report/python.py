import sys

totals = {}
for line in sys.stdin.read().splitlines()[1:]:
    region, person, quarter, amount = line.split(',')
    whole, cents = amount.split('.')
    totals[region] = totals.get(region, 0) + int(whole) * 100 + int(cents)
grand = sum(totals.values())

def row(name, cents):
    print(f'{name:<8}{cents // 100:>9}.{cents % 100:02}{100 * cents / grand:>7.1f}%')

for region in sorted(totals, key=lambda r: -totals[r]):
    row(region, totals[region])
row('Total', grand)
