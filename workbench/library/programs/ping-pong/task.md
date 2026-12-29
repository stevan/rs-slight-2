# Two processes that talk

- kind: showpiece
- needs: processes, messages
- from: a64-slight's `ping-pong`, rs-slight's `ping-pong`
- ran: python (with threads), a64-slight 848c38c, rs-slight 54ecf43

Two processes run. The first sends the second a number, waits for it to
come back, and prints `pong 1`. The second prints `ping 1` when a number
arrives and sends it back. They do this for 1, 2 and 3. Then the first
tells the second to stop, waits until it has, and prints `finished`.

The order of the lines is fixed by the waiting, and by nothing else: with
a missing wait it will sometimes come out right.
