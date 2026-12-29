prime = [False, False] + [True] * 999
for i in range(2, 32):
    if prime[i]:
        for j in range(i * i, 1001, i):
            prime[j] = False
found = [n for n in range(1001) if prime[n]]
print(f'{len(found)} primes')
print(*found[:10])
print(*found[-5:])
print(f'{sum(1 for p in found if p + 2 < 1001 and prime[p + 2])} pairs two apart')
