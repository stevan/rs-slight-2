import sys

grid = sys.stdin.read().splitlines()
rows, cols = len(grid), len(grid[0])

def after(r, c):
    n = sum(grid[(r + i) % rows][(c + j) % cols] == '#' for i in (-1, 0, 1) for j in (-1, 0, 1) if i or j)
    return '#' if n == 3 or n == 2 and grid[r][c] == '#' else '.'

for generation in range(5):
    print(f'generation {generation}')
    print('\n'.join(grid))
    grid = [''.join(after(r, c) for c in range(cols)) for r in range(rows)]
