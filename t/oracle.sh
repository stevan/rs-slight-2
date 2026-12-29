#!/bin/sh
# The first rs-slight, built from its last commit before the redo, as
# build/oracle/slight. It says what a test must print (D2). The source is
# deleted once it's built: nobody here reads it (D3).
cd "$(dirname "$0")/.." || exit 2
AT=54ecf43
[ -x build/oracle/slight ] && exit 0
rm -rf build/oracle-src && mkdir -p build/oracle || exit 1
git clone -q https://github.com/stevan/rs-slight build/oracle-src &&
    git -C build/oracle-src checkout -q "$AT" &&
    (cd build/oracle-src && cargo build -q --release --workspace) &&
    cp build/oracle-src/target/release/slight build/oracle/slight
status=$?
rm -rf build/oracle-src
[ $status -eq 0 ] && echo "build/oracle/slight: rs-slight at $AT"
exit $status
