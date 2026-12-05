# alembic external adapter template

a starting point for building an [alembic](https://github.com/cyberwitchery/alembic)
external adapter in rust. copy this repo, rename the crate, and implement
`setup`, `read`, and `write`.

## what an external adapter is

alembic delegates backend i/o to adapters. an *external* adapter is a standalone
binary that the alembic cli spawns as a subprocess: it reads a single json request
on stdin and writes a single json response on stdout. that boundary means an
adapter never links into the main binary and can target any backend, as long as it
speaks the protocol.

this template uses the rust sdk, `alembic-adapter-sdk`, which removes the
request/response boilerplate. you implement the `ExternalAdapter` trait; the
`alembic_external_main!` macro generates `main()` and runs the protocol.

the protocol has five methods:

- `read` — observe backend state for a set of types, so the engine can diff it
  against the desired inventory and build a plan.
- `write` — apply a plan's create/update/delete operations.
- `ensure_schema` — optionally provision backend schema (custom fields, types)
  before apply. defaults to a no-op.
- `preview_schema` — optionally report what `ensure_schema` would provision, so
  plan can show it without writing. defaults to an empty report, matching the
  default `ensure_schema`.
- `capabilities` — report whether the adapter is read+write (`adapter`, the
  default), write-only (`emitter`), or read-only (`observer`), so the host can
  reject `import`/`apply` up front instead of calling into a side that does
  nothing.

see [`docs/external-adapters.md`](https://github.com/cyberwitchery/alembic/blob/main/docs/external-adapters.md)
for the full request/response shapes.

## using this template

1. copy the repo (on github, use the **Use this template** button).
2. rename the package in `Cargo.toml` and the `ExampleAdapter` type in
   `src/main.rs` to your backend.
3. declare your `setup:` keys on `ExampleConfig`. the sdk deserializes the block
   into it before calling `setup`, and refuses a key it does not name.
4. implement `read` and `write`. if your backend needs schema set up first,
   uncomment and implement `ensure_schema`.

a write-only adapter (one that renders an artifact file instead of talking to
a live backend) declares the `emitter` role in `capabilities`. the host then
plans every desired object as a create and never calls `read`, so leave `read`
out; `write` renders the file. don't return an empty vec from `read`
in a read+write adapter: every object would plan as a create on every run.

## build, test, run

```bash
cargo fmt
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release
```

the repo also comes with a ci definition for github. besides the usual rust jobs
it runs two checks against a real alembic release (pinned in
`.github/workflows/ci.yml`, static binaries, no second toolchain to build):

```bash
# protocol conformance, with the runner that ships alongside alembic
alembic-adapter-test -- ./target/release/alembic-adapter-example

# the alembic cli itself spawning the adapter through examples/backend.yaml
bash tests/e2e-alembic.sh
```

both need binaries from an [alembic release](https://github.com/cyberwitchery/alembic/releases)
on your `PATH`; the e2e skips itself when `alembic` is missing.

the built binary is your adapter. wire it into alembic as an external backend
using a config like [`examples/backend.yaml`](examples/backend.yaml):

```bash
alembic plan  --backend external --backend-config examples/backend.yaml \
  -f inventory.yaml -o plan.json
alembic apply --backend external --backend-config examples/backend.yaml \
  -p plan.json
```

you can debug the protocol by hand by piping a request straight into the binary:

```bash
echo '{"version":1,"setup":{},"method":"read","schema":{"types":{}},"types":[],"state":{"mappings":{}}}' \
  | ./target/release/alembic-adapter-example
```

## license

Apache-2.0
