import re, sys
from collections import Counter

words = re.findall('[a-z]+', sys.stdin.read().lower())
count = Counter(words)
print(f'{len(words)} words, {len(count)} different')
for word, n in sorted(count.items(), key=lambda p: (-p[1], p[0]))[:10]:
    print(f'{n:4} {word}')
