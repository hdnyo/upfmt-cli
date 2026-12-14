# upfmt-cli

Small Rust CLI that turns uptime seconds into days, hours, and minutes.
Leftover seconds are dropped, and zero units are omitted from the result.

```sh
cargo run -- 93784
```

Output:

```text
1d 2h 3m
```

Pass `--stdin` to read one value per line from standard input.
