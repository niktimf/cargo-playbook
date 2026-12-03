# cargo-playbook

A Cargo subcommand that checks the shape of the Rust source files of a
workspace: how long a file is, how many items it makes visible, and the
order of its items. The rules come from the author's Rust playbook, where
they replace two shell scripts.

It parses each file with `syn` on stable Rust. It does not build the
project, so a run over a workspace takes a fraction of a second.

## Install

```sh
cargo install --locked --git https://github.com/niktimf/cargo-playbook --tag v0.2.0
```

## Use

From the workspace root:

```sh
cargo playbook
```

The command checks every `.rs` file under a `src` directory below the
root; `target` and hidden directories are skipped. It exits with 0 when no
file breaks a rule, 1 when one does, and 2 when the run itself fails (a
file cannot be read, the configuration is wrong).

```text
src/report.rs:1: 263 code lines, the limit is 250 [file-size]
src/config.rs:60: Metadata is declared below its first use at line 55 [item-order]
src/gen.rs: file-size, file-api, item-order not checked: the file does not parse
cargo playbook: 13 files checked, findings: 2, unchecked rules: 3
```

A rule that needs the syntax tree of a file that does not parse is listed
as not checked. Unchecked rules do not change the exit code: such a file
either has a `syntax` finding or carries the `syntax` marker.

Options:

- `--root <DIR>`: the directory to check, `.` by default;
- `--format json`: one JSON document with every finding, for a script or
  an agent;
- `--max-code-lines <LINES>`, `--max-visible-items <ITEMS>`: limits that
  override `Cargo.toml`;
- `--rules`: list the rules and exit; it takes no other option.

## Rules

- `file-size`: a file holds at most 250 code lines. A code line holds at
  least one token: blank lines, comments, doc comments and top-level items
  under `#[cfg(test)]` do not count, wherever such an item stands.
- `file-api`: at most 5 top-level items are visible outside the file:
  functions, types, traits, constants and statics with `pub`, `pub(crate)`
  or `pub(super)`. Methods, `pub use`, `pub mod` and items under
  `#[cfg(test)]` do not count, so a `lib.rs` or `mod.rs` that only
  declares and re-exports passes.
- `item-order`: a type is declared above the first type, `impl` or free
  function that uses it (a field, a signature, a body), a free function
  above the first function that calls it, and an inherent `impl` follows
  its type with only other `impl` blocks of that type in between. Two
  types that use each other may come in either order. A method call
  `.name`, a field `name:` and a name after a path other than `self::`,
  such as `Other::name`, `module::name` or `crate::name`, are not uses.
  The rule follows the groups of Clippy's `arbitrary_source_item_ordering`:
  constants, statics, macro definitions, modules and `extern` blocks come
  before all types and `impl` blocks, so they may use a type declared
  below them, and free functions come after them, so a function used only
  by `impl` blocks may stand below them. A macro call is ordered by the
  items it expands to, so a type it uses stands above it. The rule reads
  nothing inside a top-level item under `#[cfg(test)]`, but such an item
  between a type and its inherent `impl` stands between them, unless it
  is an `impl` of that type.
- `syntax`: the file parses. The other rules need the syntax tree, so for
  a file that does not parse they are reported as not checked.

## Exceptions

A file that has to break a rule names the rule and the reason on a comment
line of its own:

```rust
// cargo-playbook(file-size): generated lookup table
// cargo-playbook(file-api): the C ABI, one function per operation
// cargo-playbook(item-order): generated bindings keep the order of the C header
// cargo-playbook(syntax): gen blocks are unstable
```

A marker without a reason does not count. An ordinary comment that starts
with the name of a rule, like `// file-size: in bytes`, is not a marker;
neither is the form `// file-size: <reason>` that versions before 0.2.0
read. A marker is a comment: a line inside a string literal, such as test
data that shows a marker, does not count, while a marker line inside a
block comment does. The `syntax` marker exempts the file from the
`syntax` rule only: the rules it does not exempt with their own markers
are listed as not checked.

## Configuration

The limits can be set in the root `Cargo.toml`:

```toml
[workspace.metadata.playbook]
max-code-lines = 300
max-visible-items = 8
```

A single package without `[workspace]` uses `[package.metadata.playbook]`.
An unknown key fails the run, so a misspelled limit is not ignored. A
limit is at least 1: `0` fails the run here and on the command line.

## Limits of the approach

The checks see the syntax of one file: macros are not expanded and names
are matched as written, without name resolution. An item produced by a
macro is not counted, and a local variable named like a later function
counts as a use of it.

## License

MIT
