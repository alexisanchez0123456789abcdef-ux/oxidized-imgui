# Oxidized ImGUI

An implementation of ImGui in Rust, compatible with [Dear ImGui](https://github.com/ocornut/imgui).

**Status: alpha.** The model is implemented in [`rust/`](rust/) and checked against the reference:
**198** scenarios produce the same draw data as Dear ImGui, byte for byte, and the API surface covers
all **377** declarations in `imgui.h`. Seven entry points are deliberate no-ops — the platform and
allocator ones, which need a backend or a design change, and the demo window. What is measured, what
is not done and why is in [`docs/BALANCE.md`](docs/BALANCE.md).

## What this is

A ground-up Rust implementation of ImGui's immediate-mode model: not a binding, and not a
different API. Widgets are called every frame the same way as upstream, and the identifier stack,
layout rules and draw data are meant to match Dear ImGui's semantics, so existing ImGui knowledge
carries over unchanged.

Compatibility is pursued in this order. Each row assumes the row above holds:

| Goal | Meaning | State |
| --- | --- | --- |
| Behaviour | same geometry, visibility and draw data for the same sequence of calls | the contract; 198 goldens compared byte for byte |
| Rust API | a Rust crate shaped like ImGui: same calls, same semantics, safe by default | in place: 377 of 377 declarations |
| Other languages | a C ABI and bindings, if a real need appears | later, not promised |

**No C++ binary compatibility is attempted.** Rust cannot reproduce C++ mangled symbols, `ImGuiIO`
layout or `std::` types across the boundary, and a drop-in replacement of an existing ImGui build
is not a goal. What matters here is that a Rust program gets ImGui's behaviour and ImGui's shape.

## What this is not

- Not a binding or wrapper of the C++ library: no FFI into Dear ImGui at run time.
- Not a redesign in the spirit of `egui`: the goal is parity with ImGui's model, not a cleaner one.
- Not a C++ ABI shim, and not affiliated with or endorsed by the Dear ImGui project.

## Repository layout

| Path | Contents |
| --- | --- |
| `imgui*.cpp`, `imgui.h`, `backends/`, `examples/`, `docs/` | upstream Dear ImGui C++ reference, kept intact (see [`docs/README.md`](docs/README.md)) |
| [`rust/`](rust/) | the Rust crate under `crates/`, and the harness that proves it: `tools/oracle` (struct sizes, offsets and constants), `tools/conformance` (the reference driver and its golden dumps), `tools/ranges` (one-off probes) and `tools/progress` (the gates) |

Upstream is vendored as-is so the reference can be rebuilt and diffed at any time; the Rust side
never edits it.

## Why a fork
The C++ tree is the oracle: compatibility means "the Rust does what this code does". A fork keeps
the reference, the issues and the diff against `ocornut/imgui` in one place. Provenance, scope and
the sync policy are in [`FORK.md`](FORK.md); the plan is in [`docs/ROADMAP.md`](docs/ROADMAP.md).

## Port status
What is done, what is not and why: [`docs/BALANCE.md`](docs/BALANCE.md). It carries the three gates
(API coverage 377/377, 198 goldens byte for byte, 323 tests), the **seven** functions that are still
no-ops with one line of reasoning each, and what is open with its measurement — the angled header
row's two pixels and the winit backend's border letters. The round-by-round trail is in
[`docs/TRASPASO.md`](docs/TRASPASO.md).

## License

MIT, as upstream ([`LICENSE.txt`](LICENSE.txt)); the Dear ImGui copyright notice is preserved.
"Dear ImGui", "ImGui" and its logo belong to Omar Cornut: this project is independent and only
refers to them.
