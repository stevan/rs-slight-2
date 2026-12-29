//! Processes: a run queue and mailboxes, all of it in Rust (D17). Each
//! `proc/run` installs a prompt whose handler is `Word::SCHED`, and a process
//! is what's above it: its frames, and a segment for each handler it's
//! inside. Those are cut off when it waits and joined on again, never copied.
//!
//! A process that's over is in no table. Its result is kept only for whoever
//! is joining it, or else for its parent, unless it was detached.

use std::collections::{HashMap, VecDeque};

use crate::machine::{Fault, Machine};
use crate::printer;
use crate::word::{Tag, Word};

/// A process's value, or the error that ended it.
type Outcome = Result<Word, Word>;

/// A process that isn't running: `k`, and the segments above the prompt.
#[derive(Clone, Copy)]
pub struct Stack {
    pub k: Word,
    pub segments: Word,
}

/// What a queued process does when its turn comes.
enum Next {
    Start(Word),
    Give(Stack, Word),
    /// Performs an error where the process left off.
    Raise(Stack, Word),
}

impl Next {
    fn of(stack: Stack, outcome: Outcome) -> Next {
        match outcome {
            Ok(value) => Next::Give(stack, value),
            Err(payload) => Next::Raise(stack, payload),
        }
    }
}

#[derive(Default)]
enum Wait {
    /// Running, or in the queue.
    #[default]
    No,
    Mail(Stack),
    /// For another to end.
    End(Stack),
    /// For the answer to an ask, at this address.
    Answer(Stack, u32),
}

/// An ask that is waiting for its answer: who asked, and whom.
struct Ask {
    asker: u64,
    target: u64,
}

/// The addresses in use, by number. A number is given again once the
/// collector finds no value holding its address, as a symbol's is (D21, D25):
/// a reply needs the address, so none can reach a later ask.
#[derive(Default)]
pub(crate) struct Addresses {
    in_use: Vec<bool>,
    free: Vec<u32>,
}

impl Addresses {
    fn make(&mut self) -> u32 {
        let id = match self.free.pop() {
            Some(id) => id,
            None => {
                self.in_use.push(false);
                (self.in_use.len() - 1) as u32
            }
        };
        self.in_use[id as usize] = true;
        id
    }

    /// Frees each address in use that `reached` says nothing holds. Called
    /// after a collection, with what it found.
    pub fn free_unreachable(&mut self, reached: impl Fn(u32) -> bool) {
        for (id, in_use) in self.in_use.iter_mut().enumerate() {
            if *in_use && !reached(id as u32) {
                *in_use = false;
                self.free.push(id as u32);
            }
        }
    }
}

#[derive(Default)]
struct Process {
    parent: u64,
    mail: VecDeque<Word>,
    wait: Wait,
    joiners: Vec<u64>,
    /// Children that are over, and not joined yet.
    unclaimed: HashMap<u64, Outcome>,
    detached: bool,
}

/// One `proc/run`. The one running is the last of the machine's.
#[derive(Default)]
pub struct Sched {
    queue: VecDeque<(u64, Next)>,
    procs: HashMap<u64, Process>,
    /// Pids are never used again.
    last: u64,
    current: u64,
    /// Process 1's result, once it has one.
    main: Option<Outcome>,
    /// The asks not yet answered, by address. An address leaves this when its
    /// answer comes or its asker or target ends.
    asks: HashMap<u32, Ask>,
}

impl Sched {
    fn spawn(&mut self, thunk: Word, detached: bool) -> u64 {
        self.last += 1;
        let process = Process {
            parent: self.current,
            detached,
            ..Process::default()
        };
        self.procs.insert(self.last, process);
        self.queue.push_back((self.last, Next::Start(thunk)));
        self.last
    }

    fn running(&mut self) -> &mut Process {
        self.procs
            .get_mut(&self.current)
            .expect("the running process is alive")
    }

    /// Every word the scheduler holds, for the collector. An ask's address
    /// is held while the ask waits.
    pub fn roots(&self) -> impl Iterator<Item = Word> + '_ {
        fn outcome(o: &Outcome) -> Word {
            match *o {
                Ok(w) | Err(w) => w,
            }
        }
        let queued = self.queue.iter().flat_map(|(_, next)| match *next {
            Next::Start(thunk) => [thunk, Word::NIL, Word::NIL],
            Next::Give(s, w) | Next::Raise(s, w) => [s.k, s.segments, w],
        });
        let parked = self.procs.values().flat_map(|p| {
            let stack = match p.wait {
                Wait::Mail(s) | Wait::End(s) | Wait::Answer(s, _) => [s.k, s.segments],
                Wait::No => [Word::NIL; 2],
            };
            stack
                .into_iter()
                .chain(p.mail.iter().copied())
                .chain(p.unclaimed.values().map(outcome))
        });
        let asking = self.asks.keys().map(|&a| Word::address(a));
        queued
            .chain(parked)
            .chain(self.main.iter().map(outcome))
            .chain(asking)
    }
}

impl Machine<'_> {
    /// Whether a process call is inside a run. Outside one it's performed,
    /// as `(name args ...)`, for whatever handler there is.
    fn outside(&mut self, name: &str, args: &[Word]) -> Option<Result<Word, Fault>> {
        if !self.scheds.is_empty() {
            return None;
        }
        let mut call = Word::NIL;
        for &arg in args.iter().rev() {
            call = self.heap.cons(arg, call);
        }
        let name = self.syms.intern(name);
        let call = self.heap.cons(name, call);
        Some(self.perform(call).map(|()| Word::UNBOUND))
    }

    fn sched(&mut self) -> &mut Sched {
        self.scheds.last_mut().expect("inside proc/run")
    }

    fn pid(&mut self, pid: u64) -> Word {
        self.heap.number(pid as f64, false)
    }

    /// The pid a value names, if it's a whole number that could be one.
    fn as_pid(&self, w: Word) -> Result<u64, Fault> {
        match self.heap.as_number(w) {
            Some(x) if x >= 0.0 && x.fract() == 0.0 => Ok(x as u64),
            _ => Err(Fault::new("not-a-pid", w)),
        }
    }

    /// Runs the next process in the queue, or ends the run if there's none.
    /// The registers are its own when this returns.
    fn dispatch(&mut self) -> Result<(), Fault> {
        let sched = self.sched();
        let Some((pid, next)) = sched.queue.pop_front() else {
            return self.end_run();
        };
        sched.current = pid;
        match next {
            Next::Start(thunk) => self.invoke(thunk, &[]),
            Next::Give(stack, value) => {
                self.restore(stack);
                self.give(value);
                Ok(())
            }
            Next::Raise(stack, payload) => {
                self.restore(stack);
                Err(Fault::Raise(payload))
            }
        }
    }

    /// Nothing can run: whoever's still waiting is dropped, and `proc/run`
    /// gives what process 1 did.
    fn end_run(&mut self) -> Result<(), Fault> {
        let sched = self.scheds.pop().expect("inside proc/run");
        self.leave_segment();
        match sched.main {
            Some(Ok(value)) => {
                self.give(value);
                Ok(())
            }
            Some(Err(payload)) => Err(Fault::Raise(payload)),
            None => {
                let mut pids: Vec<u64> = sched.procs.into_keys().collect();
                pids.sort_unstable();
                let mut list = Word::NIL;
                for pid in pids.into_iter().rev() {
                    let pid = self.pid(pid);
                    list = self.heap.cons(pid, list);
                }
                Err(Fault::new("deadlock", list))
            }
        }
    }

    /// Stops the running process, puts it at the back of the queue with what
    /// it's to be given, and runs the next.
    fn requeue(&mut self, outcome: Outcome) -> Result<Word, Fault> {
        let stack = self.suspend();
        let sched = self.sched();
        let next = Next::of(stack, outcome);
        sched.queue.push_back((sched.current, next));
        self.dispatch()?;
        Ok(Word::UNBOUND)
    }

    /// Gives `value`, after the others have had a turn.
    fn later(&mut self, value: Word) -> Result<Word, Fault> {
        if self.sched().queue.is_empty() {
            return Ok(value);
        }
        self.requeue(Ok(value))
    }

    fn park(&mut self, wait: impl FnOnce(Stack) -> Wait) -> Result<Word, Fault> {
        let stack = self.suspend();
        self.sched().running().wait = wait(stack);
        self.dispatch()?;
        Ok(Word::UNBOUND)
    }

    /// The running process is over, with a value or an error.
    pub(crate) fn finish(&mut self, outcome: Outcome) -> Result<(), Fault> {
        self.suspend();
        let sched = self.sched();
        let pid = sched.current;
        let process = sched
            .procs
            .remove(&pid)
            .expect("the running process is alive");
        self.forget_asks(pid);
        if let (Err(payload), true) = (outcome, process.joiners.is_empty()) {
            self.report(pid, payload);
        }
        let sched = self.sched();
        if pid == 1 {
            sched.main = Some(outcome);
        }
        if !process.joiners.is_empty() {
            // The last to ask is the first woken, as in the first rs-slight.
            for joiner in process.joiners.into_iter().rev() {
                let Some(waiting) = sched.procs.get_mut(&joiner) else {
                    continue;
                };
                if let Wait::End(stack) = std::mem::take(&mut waiting.wait) {
                    sched.queue.push_back((joiner, Next::of(stack, outcome)));
                }
            }
        } else if !process.detached {
            if let Some(parent) = sched.procs.get_mut(&process.parent) {
                parent.unclaimed.insert(pid, outcome);
            }
        }
        self.dispatch()
    }

    /// The asks that `pid` made are dropped. Those it was waiting for are
    /// over: each asker is raised with `(error ended pid)`.
    fn forget_asks(&mut self, pid: u64) {
        let sched = self.sched();
        let addresses: Vec<u32> = sched
            .asks
            .iter()
            .filter(|(_, ask)| ask.asker == pid || ask.target == pid)
            .map(|(&address, _)| address)
            .collect();
        let mut waiting = Vec::new();
        for address in addresses {
            let ask = sched.asks.remove(&address).expect("listed above");
            if ask.target != pid {
                continue;
            }
            if let Some(asker) = sched.procs.get_mut(&ask.asker) {
                if let Wait::Answer(stack, _) = std::mem::take(&mut asker.wait) {
                    waiting.push((ask.asker, stack));
                }
            }
        }
        if waiting.is_empty() {
            return;
        }
        let pid = self.pid(pid);
        let payload = self.error("ended", pid);
        let sched = self.sched();
        for (asker, stack) in waiting {
            sched.queue.push_back((asker, Next::Raise(stack, payload)));
        }
    }

    /// Says that a process failed with nobody joining it.
    fn report(&mut self, pid: u64, payload: Word) {
        let mut text = format!("process {pid} died: ");
        printer::write(&mut text, &self.heap, &self.syms, &self.records, payload);
        self.line(&text);
    }

    pub(crate) fn proc_run(&mut self, thunk: Word) -> Result<Word, Fault> {
        let mut sched = Sched::default();
        sched.spawn(thunk, false);
        self.scheds.push(sched);
        self.enter_prompt();
        self.dispatch()?;
        Ok(Word::UNBOUND)
    }

    /// The child waits its turn, and the parent carries straight on.
    pub(crate) fn proc_spawn(&mut self, thunk: Word, detached: bool) -> Result<Word, Fault> {
        if let Some(performed) = self.outside("proc/spawn", &[thunk]) {
            return performed;
        }
        let pid = self.sched().spawn(thunk, detached);
        Ok(self.pid(pid))
    }

    pub(crate) fn proc_self(&mut self) -> Result<Word, Fault> {
        if let Some(performed) = self.outside("proc/self", &[]) {
            return performed;
        }
        let pid = self.sched().current;
        Ok(self.pid(pid))
    }

    /// The sender goes to the back of the queue, and after it the receiver,
    /// if it was waiting.
    pub(crate) fn proc_send(&mut self, to: Word, message: Word) -> Result<Word, Fault> {
        if let Some(performed) = self.outside("proc/send", &[to, message]) {
            return performed;
        }
        let to = match self.as_pid(to) {
            Ok(to) => to,
            // The sender's mistake ends it, and no `try` hears of it.
            Err(fault) => {
                let payload = self.payload(fault)?;
                self.finish(Err(payload))?;
                return Ok(Word::UNBOUND);
            }
        };
        let mut woken = None;
        // A message to a process that's over is dropped.
        if let Some(receiver) = self.sched().procs.get_mut(&to) {
            match receiver.wait {
                Wait::Mail(stack) => {
                    receiver.wait = Wait::No;
                    woken = Some((to, Next::Give(stack, message)));
                }
                _ => receiver.mail.push_back(message),
            }
        }
        let Some(woken) = woken else {
            return self.later(message);
        };
        let stack = self.suspend();
        let sched = self.sched();
        let sender = (sched.current, Next::Give(stack, message));
        sched.queue.extend([sender, woken]);
        self.dispatch()?;
        Ok(Word::UNBOUND)
    }

    pub(crate) fn proc_recv(&mut self) -> Result<Word, Fault> {
        if let Some(performed) = self.outside("proc/recv", &[]) {
            return performed;
        }
        match self.sched().running().mail.pop_front() {
            Some(message) => self.later(message),
            None => self.park(Wait::Mail),
        }
    }

    pub(crate) fn proc_join(&mut self, target: Word) -> Result<Word, Fault> {
        if let Some(performed) = self.outside("proc/join", &[target]) {
            return performed;
        }
        let pid = self.as_pid(target)?;
        let sched = self.sched();
        let current = sched.current;
        if pid == current {
            return Err(Fault::new("join-self", target));
        }
        if let Some(outcome) = sched.running().unclaimed.remove(&pid) {
            return self.requeue(outcome);
        }
        match sched.procs.get_mut(&pid) {
            Some(process) => {
                process.joiners.push(current);
                self.park(Wait::End)
            }
            None => Err(Fault::new("no-process", target)),
        }
    }

    /// Sends `message` with an address at its end, and waits for the answer
    /// that `proc/reply` sends there. The target is raised as ended if it has
    /// ended, or ends before it answers.
    pub(crate) fn proc_ask(&mut self, target: Word, message: Word) -> Result<Word, Fault> {
        if let Some(performed) = self.outside("proc/ask", &[target, message]) {
            return performed;
        }
        let pid = self.as_pid(target)?;
        if !self.sched().procs.contains_key(&pid) {
            return Err(Fault::new("ended", target));
        }
        let address = self.addresses.make();
        let letter = self.with_address(message, Word::address(address))?;
        let sched = self.sched();
        let asker = sched.current;
        sched.asks.insert(address, Ask { asker, target: pid });
        // The target is woken if it waits, and otherwise has the message
        // queued; the asker waits, so it isn't queued behind it.
        let receiver = sched.procs.get_mut(&pid).expect("checked above");
        match receiver.wait {
            Wait::Mail(stack) => {
                receiver.wait = Wait::No;
                sched.queue.push_back((pid, Next::Give(stack, letter)));
            }
            _ => receiver.mail.push_back(letter),
        }
        self.park(|stack| Wait::Answer(stack, address))?;
        Ok(Word::UNBOUND)
    }

    /// The answer to an ask. The replier goes to the back of the queue, and
    /// after it the asker, as for a send. An address nobody waits on drops it.
    pub(crate) fn proc_reply(&mut self, address: Word, value: Word) -> Result<Word, Fault> {
        if let Some(performed) = self.outside("proc/reply", &[address, value]) {
            return performed;
        }
        let Tag::Address(id) = address.tag() else {
            return Err(Fault::new("not-an-address", address));
        };
        let sched = self.sched();
        let Some(ask) = sched.asks.remove(&id) else {
            return self.later(Word::NIL);
        };
        let waiting = match sched.procs.get_mut(&ask.asker) {
            Some(asker) => match asker.wait {
                Wait::Answer(stack, at) if at == id => {
                    asker.wait = Wait::No;
                    Some(stack)
                }
                _ => None,
            },
            None => None,
        };
        let Some(stack) = waiting else {
            return self.later(Word::NIL);
        };
        let replier = self.suspend();
        let sched = self.sched();
        let me = (sched.current, Next::Give(replier, Word::NIL));
        sched.queue.extend([me, (ask.asker, Next::Give(stack, value))]);
        self.dispatch()?;
        Ok(Word::UNBOUND)
    }

    /// The message with `address` added at its end, as `proc/ask` sends it.
    fn with_address(&mut self, message: Word, address: Word) -> Result<Word, Fault> {
        let mut items = Vec::new();
        let mut at = message;
        while self.heap.is_pair(at) {
            let [item, rest] = self.heap.get(at);
            items.push(item);
            at = rest;
        }
        if at != Word::NIL {
            return Err(Fault::new("not-a-list", message));
        }
        let mut letter = self.heap.cons(address, Word::NIL);
        for &item in items.iter().rev() {
            letter = self.heap.cons(item, letter);
        }
        Ok(letter)
    }

    pub(crate) fn proc_detach(&mut self, target: Word) -> Result<Word, Fault> {
        if let Some(performed) = self.outside("proc/detach", &[target]) {
            return performed;
        }
        let pid = self.as_pid(target)?;
        let sched = self.sched();
        let current = sched.current;
        if let Some(child) = sched.procs.get_mut(&pid) {
            if child.parent == current {
                child.detached = true;
            }
        }
        sched.running().unclaimed.remove(&pid);
        Ok(target)
    }

    /// What `recv` calls with a message nothing fits, unless the program
    /// defines its own.
    pub(crate) fn dead_letter(&mut self, message: Word) -> Result<Word, Fault> {
        if let Some(performed) = self.outside("proc/self", &[]) {
            return performed;
        }
        let pid = self.sched().current;
        let mut text = format!("process {pid} dropped a message nothing fits: ");
        printer::write(&mut text, &self.heap, &self.syms, &self.records, message);
        self.line(&text);
        Ok(Word::NIL)
    }

    /// What the scheduler has to say goes where `print` does. There's nobody
    /// to tell if it can't be written.
    fn line(&mut self, text: &str) {
        let _ = writeln!(self.out, "{text}");
    }
}
