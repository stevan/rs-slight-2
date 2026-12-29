import re, sys

def evaluate(text):
    stack = []
    for word in text.split():
        if re.fullmatch(r'-?\d+', word):
            stack.append(int(word))
            continue
        if word not in ('+', '-', '*', '/'):
            return f'error: unknown word {word}'
        if len(stack) < 2:
            return 'error: not enough numbers'
        b, a = stack.pop(), stack.pop()
        if word == '/' and b == 0:
            return 'error: division by zero'
        stack.append(a + b if word == '+' else a - b if word == '-' else a * b if word == '*'
                     else abs(a) // abs(b) * (1 if (a < 0) == (b < 0) else -1))
    return str(stack[0]) if len(stack) == 1 else 'error: too many numbers'

for line in sys.stdin.read().splitlines():
    print(f'{line} = {evaluate(line)}')
