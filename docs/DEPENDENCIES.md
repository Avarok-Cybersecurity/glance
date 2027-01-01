# Dependencies

Every other package that reaches your machine with glance 0.1.2: all levels, what npm installs and
what is built into the files, 64-bit Linux. Both counted in the same way on 1 January 2027:

| | packages besides itself |
|---|---:|
| glance 0.1.2 | 16 |
| axe-core 4.14.1 | 21 or more |

Neither installs another package; the numbers are what is built into the published file. glance's 16 are Rust crates,
compiled to WebAssembly. axe-core's 21 are those its `LICENSE-3RD-PARTY.txt` names, so there may be more.

| Package | What it does here | Contains | Published by |
|---|---|---|---|
| `cfg-if` 1.0.5 | Conditional compilation in wasm-bindgen | neither | The Rust project |
| `equivalent` 1.0.3 | Lookup trait of hashbrown and indexmap | neither | Josh Stone |
| `foldhash` 0.2.0 | The hash function of the lookup tables | `unsafe` | Orson Peters |
| `hashbrown` 0.17.2 | Lookup tables of one run | `unsafe` | The Rust project |
| `indexmap` 2.14.2 | Keeps the order of keys in JSON objects | `unsafe` | bluss, Josh Stone |
| `itoa` 1.0.19 | Writes whole numbers as JSON | `unsafe` | David Tolnay |
| `libm` 0.2.16 | Floating-point functions for colour and contrast | `unsafe`, build script | The Rust project |
| `memchr` 2.8.3 | Searches text while JSON is read | `unsafe` | Andrew Gallant |
| `once_cell` 1.21.4 | Part of the call path between JavaScript and WebAssembly | `unsafe` | Alex Kladov, Michal 'vorner' Vaner |
| `serde` 1.0.229 | Describes the data that crosses between the page and the rules | `unsafe`, build script | David Tolnay |
| `serde_core` 1.0.229 | Part of serde | `unsafe`, build script | David Tolnay |
| `serde_json` 1.0.154 | Reads and writes that data as JSON | `unsafe`, build script | David Tolnay |
| `unicode-ident` 1.0.27 | Part of wasm-bindgen | `unsafe` | David Tolnay |
| `wasm-bindgen-shared` 0.2.129 | Part of wasm-bindgen | build script | Ingvar Stepanyan, daxpedda, Guy Bedford |
| `wasm-bindgen` 0.2.129 | The binding between JavaScript and WebAssembly | `unsafe`, build script | Ingvar Stepanyan, daxpedda, Guy Bedford |
| `zmij` 1.0.23 | Writes other numbers as JSON | `unsafe`, build script | David Tolnay |

An exact pin (`"@avarok/glance": "0.1.2"`) means that no later version reaches you before you choose it.
