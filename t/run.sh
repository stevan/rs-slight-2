#!/bin/sh
# Golden tests: build each program in t/, examples/ and docs/guide/code/
# that has a .expected next to it (or the files given), run it, and diff what it prints against the .expected: stdout
# and stderr together, then "exit: N" if it exits with N other than 0.
# A line "; stdin: bytes" is what the test reads from stdin, written with
# printf %b's escapes (\n, \t, \\, \0nnn in octal; \033 is ESC); without
# one, stdin is empty. "; args: words" gives the program its arguments,
# split at spaces, and "; env: NAME=value ..." sets variables for it.
# A file beside it, NAME.stdin or NAME.args, does as well, and is how a
# program from workbench/library/ has them.
# $JOBS tests run at once (default: one per CPU). Each says ok or FAIL as
# it finishes; what each failure printed comes at the end, in order.
cd "$(dirname "$0")/.." || exit 2

# What a program's name ends with, and how one becomes something to run:
# build SOURCE OUTPUT leaves an executable at OUTPUT, or fails and says
# why. $SLIGHT is another slight to run, the oracle, say.
# A program runs where it is, so that an error names it as it was given.
EXT=.slight
build() {
    printf '#!/bin/sh\ncd "%s" && exec "%s" "%s" "$@"\n' "$PWD/$(dirname "$1")" "${SLIGHT:-$PWD/target/release/slight}" "$(basename "$1")" >"$2" && chmod +x "$2"
}

# A test that runs longer than $TIMEOUT seconds is killed, and fails.
# (macOS has no timeout(1).)
TIMEOUT=${TIMEOUT-60}
OUTPUT_BLOCKS=${OUTPUT_BLOCKS-16384}
export TIMEOUT OUTPUT_BLOCKS

# What every test assumes of the runtime. Add each knob here as the
# runtime gains it, so that no test depends on the machine it runs on:
# the virtual clock, the random seed, the epoch, the heap cap, the
# collector's poison. (None exist at step 0.)
# export LANG_CLOCK=virtual
# export LANG_SEED=1

# It runs in a directory of its own, empty, so that a file it writes is
# there for no other test, nor for itself next time. What it prints goes
# to a file: a loop that prints without end is
# stopped by the system at $OUTPUT_BLOCKS blocks of 512 bytes. The time is
# an alarm, which survives exec, so nothing is left in the background to
# kill: a Mac's sh reports every job it finds killed. Python ignores two
# signals that the program must not. (From curly and SMOL.)
output() {
    rm -rf "$1.dir"
    set -f                                  # $3 and $4 are split into words, not globbed
    ( here=$(pwd); mkdir "$1.dir" && cd "$1.dir" && ulimit -f "$OUTPUT_BLOCKS" && exec env $4 python3 -I -c '
import os, signal, sys
for s in (signal.SIGPIPE, signal.SIGXFSZ):
    signal.signal(s, signal.SIG_DFL)
signal.alarm(int(sys.argv[1]))
os.execv(sys.argv[2], sys.argv[2:])' "$TIMEOUT" "$here/$1" $3 <"$here/$2" >"$here/$1.output" 2>&1 ) 2>/dev/null
    status=$?
    set +f
    if [ $status -eq 153 ]; then            # 128 and SIGXFSZ
        echo "stopped: it printed more than $OUTPUT_BLOCKS blocks of 512 bytes"
    else
        cat "$1.output"
    fi
    rm -rf "$1.output" "$1.dir"
    [ $status -eq 142 ] && echo "killed after ${TIMEOUT}s"       # 128 and SIGALRM
    [ $status -eq 0 ] || echo "exit: $status"
}

# One test, run by xargs below: its status line, and what went wrong in
# $bin.fail.
if [ "$1" = "--one" ]; then
    src=$2
    name=$(basename "$src")
    name=${name%.*}
    bin=build/t/$name
    if [ -f "${src%.*}.stdin" ]; then
        cp "${src%.*}.stdin" "$bin.stdin"
    else
        printf '%b' "$(sed -n 's#^; stdin: ##p' "$src")" >"$bin.stdin"
    fi
    args=$(sed -n 's#^; args: ##p' "$src")
    [ -f "${src%.*}.args" ] && args=$(cat "${src%.*}.args")
    if ! build "$src" "$bin" >"$bin.fail" 2>&1; then
        echo "FAIL $name (build)"
        exit 1
    elif output "$bin" "$bin.stdin" "$args" "$(sed -n 's#^; env: ##p' "$src")" | diff -u "${src%.*}.expected" - >"$bin.fail"; then
        rm -f "$bin.fail"
        echo "ok   $name"
    else
        echo "FAIL $name"
        exit 1
    fi
    exit 0
fi

if [ $# -eq 0 ]; then
    set --
    for src in t/*$EXT examples/*$EXT docs/guide/code/*$EXT; do
        [ -f "${src%.*}.expected" ] && set -- "$@" "$src"
    done
fi
[ $# -eq 0 ] && { echo "0 tests"; exit 0; }
mkdir -p build/t
JOBS=${JOBS-$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 1)}

for src in "$@"; do
    name=$(basename "$src")
    rm -f "build/t/${name%.*}.fail"
done
printf '%s\n' "$@" | xargs -n 1 -P "$JOBS" ./t/run.sh --one

fail=0
for src in "$@"; do
    name=$(basename "$src")
    name=${name%.*}
    if [ -f "build/t/$name.fail" ]; then
        [ $fail -eq 0 ] && echo
        echo "--- $name"
        cat "build/t/$name.fail"
        fail=$((fail + 1))
    fi
done
echo "$# tests, $fail failed"
[ $fail -eq 0 ]
