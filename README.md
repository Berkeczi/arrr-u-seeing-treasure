# Arrr! U Seeing Treasure? (`arrr`)

A zero-dependency, declarative domain-specific language implemented in Rust that transforms Golden Age pirate treasure scrolls into ASCII maps.

---

## Quick Start

### Prerequisites
- Rust toolchain (`rustc` and `cargo` 1.85+)

### Build & Run
```bash
# Run a scroll
cargo run -- examples/treasure.arrr

# Run the Rust test suite
cargo test
```

The executable accepts one `.arrr` file, validates its syntax and semantics,
and renders the resulting ASCII treasure chart. The
[language specification](docs/SPEC.md) defines the scroll syntax and chart
semantics.

Pass `--tree` before or after the input path to print the parsed AST before the
rendered chart:

```bash
cargo run -- --tree examples/treasure.arrr
```


## Example Scroll & Output

The complete [example scroll](examples/treasure.arrr)
```Souls of the dead tell that this place is treacherous.
Land on the west shore of "Isla de Muerta" and begin your search.
March 5 paces east to find "Mount Ignis" from there
the "Lone Palm" lies 2 paces north,
the "Skull Rock" lies 1 pace south and 1 pace east.
March 4 paces east to find "Jaguar Temple" from there
the "Sunken Altar" lies 2 paces north.
March 3 paces south and 3 paces east.
X marks the spot!
```
 produces this
[rendered chart](examples/treasure.out).
```
    ISLA DE MUERTA
+-------------------+
|~~~~~~~~~~~~~~~~~~~|
|~~~~~~~~~~~~~~~~~~~|
|~~...............~~|
|~~...............~~|
|~~.....T...&.....~~|
|~~...............~~|
|~~@----^---#.....~~|
|~~......H..|.....~~|
|~~.........|.....~~|
|~~.........---X..~~|
|~~...............~~|
|~~...............~~|
|~~~~~~~~~~~~~~~~~~~|
|~~~~~~~~~~~~~~~~~~~|
+-------------------+
Legend:
  ~  Sea              .  Sand             @  West Shore
  ^  Mount Ignis      T  Lone Palm        H  Skull Rock
  #  Jaguar Temple    &  Sunken Altar     -  Trail (-/|)
  X  Treasure
```
Run it locally with:

```bash
cargo run -- examples/treasure.arrr
```

## Compiler & Interpreter Architecture

The CLI orchestrates the pipeline: it reads the source file, then passes the
source through lexing and parsing, interprets the resulting AST, and renders
the resulting world.

| Stage | Module | Responsibility |
| :--- | :--- | :--- |
| **1. Lexing** | `src/lexer.rs` | Converts source text into positioned tokens. |
| **2. Parsing** | `src/parser.rs`, `src/ast.rs` | Validates token order and builds the typed, hierarchical AST. |
| **3. Interpretation** | `src/interpreter.rs` | Executes the AST, applies semantic constraints, and translates AST values into world operations. |
| **4. World & rendering** | `src/world.rs` | Encapsulates map state and movement/placement rules, then renders the completed chart. |

`src/main.rs` coordinates file input and these stages, then reports the chart
or any errors. Rendering currently belongs to `World` because the chart is a
direct representation of its state; it is not a separate pipeline module.

## Contributing & Testing

Implementation work should follow the behavior defined in
[`docs/SPEC.md`](docs/SPEC.md). Add focused unit and integration tests when
changing interpreter or CLI behavior.

Before submitting a change, run:

```bash
cargo fmt --check
cargo test
```

The CLI integration suite uses [`tests/fixtures/default.arrr`](tests/fixtures/default.arrr)
as a known-good starting scroll and checks its complete output against
[`default.out`](tests/fixtures/default.out). Invalid-input cases are table-driven;
to print each case's input, exit status, stdout, and stderr, run:

```bash
cargo test --test cli -- --nocapture
```

The assignment test corpus is in [`tests/fixtures/assignment/`](tests/fixtures/assignment):
ten valid scrolls are paired with `.out` chart snapshots, and ten lexical or
syntax-invalid scrolls are paired with `.err` diagnostic snapshots. The CLI
integration test checks each input against its expected exit status and output.

## CLI Behavior

- The program accepts exactly one input path:
  `arrr-u-seeing-treasure [--tree] <file.arrr>`, with `--tree` also accepted
  after the input path.
- Success returns exit status `0`; invocation errors return `2`; file-read and
  processing errors return `1`.
- Diagnostics are written to standard error. Source errors use the format
  `arrr: <line>:<column>: error: <message>`, with 1-based positions. File-read
  errors omit the source position and identify the unreadable path.
