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
