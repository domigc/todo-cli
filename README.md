# cli-todo

A tiny CLI note / TODO tracker backed by SQLite.

## Install

```sh
cargo build --release
./target/release/cli-todo --help
```

## Commands

Create a note:

```sh
./target/release/cli-todo new --title "Buy milk" --description "Get 2% milk" \
  --context personal --project errands
```

List all notes:

```sh
./target/release/cli-todo list
```

Show one note:

```sh
./target/release/cli-todo list --id 1
```

Mark a note done / undone:

```sh
./target/release/cli-todo update 1 --done true
```

Update other fields:

```sh
./target/release/cli-todo update 1 --title "Buy milk and eggs"
```

Delete a note:

```sh
./target/release/cli-todo delete 1
```

Notes are stored in `./notes.db`.
