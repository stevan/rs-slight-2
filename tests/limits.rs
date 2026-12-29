//! What a golden test can't see: the size of the heap, and source too big
//! to keep in a file.

use slight::Slight;

/// Runs a program, and gives what it printed, how it ended and the heap.
fn run(source: &str) -> (String, Result<(), String>, usize) {
    let mut out = Vec::new();
    let mut slight = Slight::new(&mut out);
    let result = slight.run(source);
    let bytes = slight.heap_bytes();
    (String::from_utf8(out).unwrap(), result, bytes)
}

#[test]
fn a_longer_loop_needs_no_more_heap() {
    // Uneven turns: most are small, some build a long list of strings, and
    // some make a hundred cells in a single step.
    let many = "1 ".repeat(100);
    let turns = |n: u32| {
        let (out, result, bytes) = run(&format!(
            "(defun build (n) (if (== n 0) () (cons (concat \"item \" n) (build (dec n)))))
             (defun count (...items) (length items))
             (defun turn (i)
                 (cond
                     ((== (% i 97) 0) (length (build 500)))
                     ((== (% i 13) 0) (count {many}))
                     (#t (length (list i (concat i))))))
             (defun go (i n)
                 (if (< i n) (do (turn i) (go (inc i) n)) :done))
             (print (go 0 {n}))"
        ));
        assert_eq!((out.as_str(), result), ("done\n", Ok(())));
        bytes
    };
    assert_eq!(turns(1_000), turns(1_000_000));
}

#[test]
fn a_list_nested_100_000_deep_is_read() {
    let deep = "(".repeat(100_000) + &")".repeat(100_000);
    let (out, result, _) = run(&format!(
        "(defun nest (n inside) (if (== n 0) inside (nest (dec n) (list inside))))
         (define read (quote {deep}))
         (print (eq? read (nest 99999 ())))
         (define s (concat read))
         (print (eq? s (concat (nest 99999 ()))))"
    ));
    assert_eq!((out.as_str(), result), ("#t\n#t\n", Ok(())));
}

#[test]
fn code_nested_too_deep_is_an_error_at_any_depth() {
    for depth in [1_000, 20_000, 100_000] {
        for (open, close) in [("(not ", ")"), ("(do ", ")"), ("(", ")")] {
            let source = open.repeat(depth) + "1" + &close.repeat(depth);
            let (_, result, _) = run(&source);
            assert_eq!(result, Err("code nested more than 400 forms deep".into()));
        }
    }
}

#[test]
fn many_clauses_and_lets_are_not_nesting() {
    let lets = "(let x (inc x))".repeat(10_000);
    let clauses = "((== x 0) 0)".repeat(10_000);
    let (out, result, _) = run(&format!(
        "(defun f (x) {lets} (cond {clauses} (#t x))) (print (f 0))"
    ));
    assert_eq!((out.as_str(), result), ("10000\n", Ok(())));
}

#[test]
fn a_string_too_long_is_an_error() {
    let (_, result, _) = run("(defun double (s) (double (concat s s))) (double \"x\")");
    assert_eq!(result, Err("unhandled: (error too-long ())".into()));
}

#[test]
fn handlers_and_matches_leave_nothing_behind() {
    // Each turn: a handler left unused, one that drops its continuation and
    // one that resumes it, an error caught, one repaired and clauses that
    // fail part way. The thunk that's always performing is resumed in tail
    // position for as long as the loop lasts.
    let turns = |n: u32| {
        let (out, result, bytes) = run(&format!(
            "(defun turn (i)
                 (handle (lambda () i) list)
                 (handle (lambda () (perform i)) list)
                 (handle (lambda () (+ 1 (perform i))) (lambda (p k) (resume k p)))
                 (try (lambda () (raise i)) (lambda (e) e))
                 (handle (lambda () (list (car i) (i 2))) (lambda (e k) (resume k list)))
                 (match (list 1 2 i) ((a b 0) a) ((a b c d) d) ((a ...r) r)))
             (defun go (i)
                 (turn i)
                 (perform i)
                 (go (inc i)))
             (print (handle (lambda () (go 0))
                            (lambda (p k) (if (< p {n}) (resume k p) :done))))"
        ));
        assert_eq!((out.as_str(), result), ("done\n", Ok(())));
        bytes
    };
    assert_eq!(turns(1_000), turns(1_000_000));
}

#[test]
fn endless_nesting_of_handlers_runs_out_of_memory() {
    // Nothing but the meta-stack grows: it's on the heap, so it's counted.
    let (_, result, _) = run("(defun f () (handle f list)) (f)");
    assert_eq!(result, Err("unhandled: (error out-of-memory ())".into()));
}

#[test]
fn forking_and_forgetting_leaves_nothing_behind() {
    // Each turn: a child nobody keeps, one detached by hand, one joined, one
    // that drops a message and one that waits with mail it never reads until
    // told to go. Each gives a list, so a result that's held is seen.
    let turns = |n: u32| {
        let (out, result, bytes) = run(&format!(
            "(defun proc/dead-letter (m) m)
             (defun child (i) (list i i i i))
             (defun serve (i)
                 (when (< i {n})
                     (fork (child i))
                     (proc/detach (fork (child i)))
                     (proc/join (fork (child i)))
                     (let picky (fork (recv (:go (child i)))))
                     (proc/send picky (child i))
                     (proc/send picky (child i))
                     (proc/send picky :go)
                     (proc/send picky (child i))
                     (proc/send (proc/self) (child i))
                     (proc/recv)
                     (proc/detach picky)
                     (serve (inc i))))
             (proc/run (lambda () (serve 0)))
             (print :done)"
        ));
        assert_eq!((out.as_str(), result), ("done\n", Ok(())));
        bytes
    };
    assert_eq!(turns(1_000), turns(100_000));
}

/// Runs a program, then collects with nothing running. What's left is what
/// the program holds: its heap, and the names in its table (D21).
fn run_and_collect(source: &str) -> (Result<(), String>, usize, usize) {
    let mut out = Vec::new();
    let mut slight = Slight::new(&mut out);
    let result = slight.run(source);
    slight.collect();
    (result, slight.heap_bytes(), slight.symbol_count())
}

#[test]
fn a_longer_loop_of_new_names_needs_no_more_names_or_heap() {
    // Every turn makes a name nothing keeps, so a loop of a million must end
    // with as many names and as much heap as one of ten thousand. (The
    // strings the loop makes size the text arena once, by ten thousand
    // turns, and then it holds that size.)
    let names = |n: u32| {
        let (result, bytes, symbols) = run_and_collect(&format!(
            "(defun go (i n)
                 (if (< i n) (do (str/to-sym (concat \"name \" i)) (go (inc i) n)) :done))
             (print (go 0 {n}))"
        ));
        assert_eq!(result, Ok(()));
        (bytes, symbols)
    };
    assert_eq!(names(10_000), names(1_000_000));
}


#[test]
fn a_loop_of_asks_and_generic_calls_needs_no_more_heap() {
    // Each ask makes an address and a message, and each call finds its
    // method through the cache: none of it may stay once it is answered.
    let turns = |n: u32| {
        let (out, result, bytes) = run(&format!(
            "(defgeneric twice (x))
             (defmethod twice ((n num)) (* 2 n))
             (defun server ()
                 (let msg (proc/recv))
                 (proc/reply (caddr msg) (twice (cadr msg)))
                 (server))
             (proc/run (lambda ()
                 (let s (proc/detach (fork (server))))
                 (defun loop (i total)
                     (if (== i {n}) total (loop (inc i) (+ total (proc/ask s (list :twice i))))))
                 (print (loop 0 0))))"
        ));
        let expected = format!("{}\n", u64::from(n) * u64::from(n - 1));
        assert_eq!((out.as_str(), result), (expected.as_str(), Ok(())));
        bytes
    };
    assert_eq!(turns(1_000), turns(100_000));
}
