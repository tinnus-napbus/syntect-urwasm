# syntect-urwasm

A self-contained WebAssembly syntax highlighter intended for Urbit's UrWasm
interpreter. It uses Syntect with the pure-Rust `fancy-regex` backend and the
syntax collection maintained by `two-face`.

The module emits styled UTF-8 byte ranges rather than HTML. Each style contains
complete light and dark presentation using the paired Catppuccin Latte and
Catppuccin Mocha themes.

## Building

```console
rustup target add wasm32-unknown-unknown
cargo run --example build-wasm -- --write
```

This builds the release module and copies it to
`desk/lib/syntect/syntect.wasm`. Use `--check` instead of `--write` to build the
module and verify that the embedded artifact is current without modifying it.

## Hoon desk

Mortar is available from
[tinnus-napbus/mortar](https://github.com/tinnus-napbus/mortar).

The `desk` directory contains the package-specific desk files. `mortar build`
combines them with the minimal UrWasm and thread dependencies in `mortar.yaml`
to produce a complete desk under `dist`:

- `desk/sur/syntect.hoon` defines structured statuses, flags, RGBA colors,
  light/dark presentations, styles, ranges, and decoder errors.
- `desk/lib/syntect.hoon` runs the embedded module, owns its allocations, and
  decodes the binary response.
- `desk/ted/highlight.hoon` exposes the high-level operation as a thread.
- `desk/lib/syntect/syntect.wasm` is the embedded release module.
- `desk/lib/syntect/syntect.css` contains the shared light/dark presentation
  classes used by the manx renderer.
- `desk/lib/syntect/syntect-light.css` and `syntect-dark.css` contain
  single-theme variants for applications with an explicit theme selector.

The Hoon tests and smoke generators live in `tests/desk`, a separate desk
overlay which is intentionally excluded from the Mortar output. To test a
built desk, copy `dist` into the mounted test desk, then copy `tests/desk` over
it before committing and running `/tests/lib`.

The ordinary library interface is synchronous:

```hoon
/-  syntect
/+  highlighter=syntect
::
=/  result=result:syntect
  (highlight:highlighter 'json' '{"answer":true}')
?-  -.result
  %&  p.result
  %|  ~&  >  p.result
      !!
==
```

`++highlight-with` accepts a different Wasm module. `++highlight-form` returns
the UrWasm monadic form for code that already manages an interpreter invocation.
Both validate the module's ABI version before allocating any memory.
`++decode` independently converts an `[length atom]` octet stream into
`result:syntect`, validating the header, counts, lengths, style indexes, range
bounds, and complete source coverage.

`++apply` applies validated ranges to the original UTF-8 source and returns the
style table with a `(list tagged-string:syntect)`. Tagged strings retain any
newlines present in their source ranges and reproduce the source exactly:

```hoon
=/  highlighted=highlighted:syntect  p.result
=/  applied=apply-result:syntect
  (apply:highlighter source highlighted)
?.  ?=(%& -.applied)
  ~&  >  p.applied
  !!
strings.p.applied
```

Each tagged string is `[style-index=@ud text=@t]`; the index addresses the
accompanying `styles` table. Because the offsets are UTF-8 byte offsets,
`++apply` also validates the supplied source length, range ordering, range
bounds, coverage, and style indexes before slicing. A non-successful Syntect
status is returned as `%highlight-failed` without being obscured by subsequent
range validation.

`++apply-manx` is the primary external rendering interface. It combines range
validation, source slicing, and rendering into a
`<pre><code>...</code></pre>` manx node. Use `++apply` instead when the caller
needs structured tagged strings rather than HTML.

`++plain-manx` renders unhighlighted source with the fixed themes' default
foreground, background, and font classes. It is suitable as a non-WASM
fallback when highlighting fails.

`++to-manx` is the lower-level renderer for a `styled-source` already returned
by `++apply`; it assumes its style indexes are valid. Each element references
stable, compositional classes for its resolved light and dark foreground,
background, and font flags. The `<pre>` carries the complete default style;
highlighted spans include only properties which differ from that default, and
default-styled text is emitted without a span. Load
`desk/lib/syntect/syntect.css` once per page; it contains every color from the
fixed Catppuccin themes and switches the dark classes with
`prefers-color-scheme`. No per-block stylesheet is generated.

Regenerate the tracked stylesheet after changing either theme:

```console
cargo run --example generate-css -- --write
```

Use `--check` in CI to detect a stale stylesheet.

The included thread can be invoked from Dojo as:

```hoon
-syntect!highlight ['json' '{"answer":true}']
```

## Exports

```c
uint32_t abi_version(void);
uint8_t *alloc(uint32_t length);
void dealloc(uint8_t *pointer, uint32_t length);
uint64_t highlight(
    const uint8_t *language_pointer,
    uint32_t language_length,
    const uint8_t *source_pointer,
    uint32_t source_length
);
```

`highlight` packs the output pointer into the low 32 bits of its return value
and the output length into the high 32 bits. The caller must eventually pass
that buffer to `dealloc`.

The language is a UTF-8 Markdown info-string. Only its first whitespace-delimited
word is used. It is matched case-insensitively against syntax names and file
extensions. Unknown languages deliberately fall back to plain text.

The two-face syntax collection is supplemented with a converted Hoon grammar
from `famousj/hoon-vscode`. Its compiled syntax dump is embedded in the WASM;
the YAML loader remains a host-side development dependency and is not included
in the runtime module. After editing `assets/Hoon.sublime-syntax`, regenerate
and verify the dump with:

```console
cargo run --example generate-syntaxes -- --write
cargo run --example generate-syntaxes -- --check
```

## Output format

All integers are little-endian. Offsets refer to bytes in the original UTF-8
source.

### Header: 24 bytes

| Offset | Type | Meaning |
| ---: | --- | --- |
| 0 | `[u8; 4]` | Magic: `SYN1` |
| 4 | `u16` | Status |
| 6 | `u16` | Flags |
| 8 | `u32` | Source byte length |
| 12 | `u32` | Style count |
| 16 | `u32` | Range count |
| 20 | `u16` | Resolved syntax-name byte length |
| 22 | `u16` | Reserved; zero |

The UTF-8 syntax name follows the header and is padded with zero bytes to a
four-byte boundary.

### Style: 20 bytes each

| Offset | Type | Meaning |
| ---: | --- | --- |
| 0 | `[u8; 4]` | Light foreground RGBA |
| 4 | `[u8; 4]` | Light background RGBA |
| 8 | `[u8; 4]` | Dark foreground RGBA |
| 12 | `[u8; 4]` | Dark background RGBA |
| 16 | `u8` | Light font flags |
| 17 | `u8` | Dark font flags |
| 18 | `u16` | Reserved; zero |

Font flags use Syntect's bit layout: bold `1`, underline `2`, italic `4`.
Styles are deduplicated across the response. Style zero is always the theme's
default style, even for empty input, so its backgrounds can style the containing
code block. A range is not required to reference every table entry.

### Range: 12 bytes each

| Offset | Type | Meaning |
| ---: | --- | --- |
| 0 | `u32` | Inclusive source-byte start |
| 4 | `u32` | Exclusive source-byte end |
| 8 | `u32` | Index into the style table |

Ranges are ordered, contiguous, nonempty, and cover the complete source. Adjacent
ranges using the same style are merged.

### Statuses

| Value | Meaning |
| ---: | --- |
| 0 | Success |
| 1 | Invalid language UTF-8 |
| 2 | Invalid source UTF-8 |
| 3 | Language string exceeds 128 bytes |
| 4 | Source exceeds 256 KiB |
| 5 | Syntect highlighting error |

### Flags

| Bit | Meaning |
| ---: | --- |
| 0 | The requested language was recognized |
| 1 | Plain-text fallback was used |
| 2 | A line over 64 KiB was left in the default style |

The length limits prevent unbounded work in an Urbit event. Inputs and outputs
remain owned by the caller and the module respectively until freed through the
matching export.
