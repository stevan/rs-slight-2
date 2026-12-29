from queue import Queue
from threading import Thread

def ponger(inbox, reply_to):
    while (n := inbox.get()) != 'stop':
        print(f'ping {n}')
        reply_to.put(n)

there, back = Queue(), Queue()
other = Thread(target=ponger, args=(there, back))
other.start()
for n in range(1, 4):
    there.put(n)
    print(f'pong {back.get()}')
there.put('stop')
other.join()
print('finished')
