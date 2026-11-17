# Qwiklets

Small, deliberately naive Rust implementations of a few *Nix coreutils, wired together into one CLI.

## Commands

```text
qw grep [-i] <QUERY> <FILE>   print lines containing QUERY (matches in red)
qw head <N> <FILE>            print the first N lines
qw tail <N> <FILE>            print the last N lines, in file order
qw wc <FILE>                  print the word count and the file name
```

`grep -i` / `grep --ignore-case` performs a case-insensitive search. Run `qw <command> --help` for the full argument list.

## Build and run

```sh
cargo build
cargo test
cargo run -- grep rust poem.txt
```
