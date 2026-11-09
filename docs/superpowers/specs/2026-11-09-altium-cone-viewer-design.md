# Altium Cone Viewer Design

**Date:** 2026-11-09

## Intent

Build a Rust desktop application that lets an engineer inspect Altium
schematic connectivity as an interactive cone view. The user can load one or
more Altium projects, inspect the source schematic, right-click a pin or net,
and open a dedicated cone tab. Each cone expansion advances one connectivity
boundary at a time so that the user can understand how a signal propagates
through a design without rendering the entire design as one undifferentiated
graph.

The application will be developed as a companion application in the
`altium-cli` workspace where practical. Reusable parsing and connectivity
functionality belongs in library crates; Rune-specific presentation remains in
a separate application crate.

The UI toolkit is [`anomalyco/rune`](https://github.com/anomalyco/rune). Rune
is pre-release, so its dependency is isolated to the viewer application and
will be pinned to a known revision during the initial implementation. The
first supported runtime target is Linux; portability to Windows and macOS is
preserved by avoiding platform-specific APIs in the library crates.

## Goals

- Load Altium projects and referenced schematic documents.
- Normalize schematic records into a stable, application-owned design model.
- Resolve connectivity across wires, junctions, labels, power objects, ports,
  hierarchical sheets, and repeated sheet instances as supported by the parser.
- Display a source schematic with pan, zoom, selection, and source navigation.
- Create independent cone tabs from a selected pin or net.
- Expand exactly one logical connection boundary at a time from any exposed
  endpoint.
- Preserve cone history, visited state, and source locations.
- Keep parser, connectivity, exploration, and UI logic independently testable.
- Produce structured diagnostics for unsupported or malformed Altium records.
- Make the first usable implementation suitable for read-only design analysis.

## Non-goals for the first implementation

- Editing or saving Altium documents.
- PCB visualization or PCB-to-schematic cross-probing.
- Full electrical-rule checking or signal-integrity analysis.
- Simulation, compilation, or FPGA synthesis.
- Replacing Altium's schematic editor.
- Supporting every historical Altium encoding before the binary schematic path
  is validated.
- Automatic global traversal of an entire design from one seed.
- Perfect automatic layout of arbitrary schematic or cone graphs.

## Anti-goals

The design must not:

- couple the connectivity engine to Rune widgets or rendering primitives;
- use parser-specific Altium records as the application API;
- identify components or pins solely by display names;
- silently discard unsupported connectivity records;
- make the command-line parser depend on a desktop graphics environment;
- mutate source files as a side effect of opening or exploring them.

## Repository and crate structure

The target structure is a Cargo workspace based on the `altium-cli` project:

```text
altium-cli/
├── crates/
│   ├── altium-format/
│   ├── altium-format-types/
│   ├── altium-format-derive/
│   ├── altium-format-spec/
│   ├── altium-connectivity/       # reusable normalized graph
│   └── altium-viewer-core/        # optional UI-independent app state
├── apps/
│   ├── altium-cli/
│   └── altium-cone-viewer/        # Rune application
└── docs/
```

If the upstream workspace cannot be used directly during the initial spike,
this repository will temporarily contain an equivalent workspace. The
crate-level API should remain suitable for later upstreaming.

The initial adapter will consume `altium-format` from the upstream Git
repository at a pinned revision rather than vendoring parser sources. This
allows the prototype to use the current `0.2` development line while keeping
the exact parser revision reproducible in `Cargo.lock`. The dependency can move
to a released crates.io version once the required schematic records are
available there.

### `altium-format`

The existing upstream parser and serializer remain the only dependency that
knows the raw Altium representation. No Rune or cone-specific code is added to
this crate.

### `altium-connectivity`

This crate adapts parsed schematic documents into application-owned types and
builds indexes for efficient lookup. It owns the interpretation of electrical
connectivity, including sheet boundaries and aliases. It should expose stable
IDs, source locations, names, and diagnostics without exposing parser records.

### `altium-viewer-core`

This crate is optional until the first UI spike demonstrates that the state is
large enough to justify it. If used, it owns project/session state, document
and cone tabs, commands, selections, and UI-neutral view models. It does not
know Rune types.

### `altium-cone-viewer`

This binary owns Rune integration, the source schematic canvas, cone canvas,
menus, context menus, keyboard shortcuts, and visual layout. It consumes
`altium-connectivity` and `altium-viewer-core` through regular Rust APIs.

### `altium-cli`

The existing CLI remains headless. A future `view` command may launch the
viewer, but it must be a thin optional integration and must not force GUI
libraries into normal CLI builds.

## Normalized design model

The normalized model uses opaque stable IDs rather than names as identity:

- `DocumentId`: one schematic document or sheet instance.
- `ComponentId`: one placed component or sheet symbol instance.
- `PinId`: one logical pin belonging to a component.
- `NetId`: one resolved electrical net.
- `EndpointId`: a pin, port, sheet boundary, or other expandable terminal.
- `WireId`: one source wire segment or connected wire group.
- `SourceLocation`: source document, record identity, and coordinates.

The model must retain enough provenance to navigate from any normalized object
back to its source schematic. Display names, references, pin numbers, and net
labels are properties, not identity keys, because duplicate labels and
repeated hierarchical instances are valid design cases.

The model should provide indexes for:

- endpoint to owning component;
- endpoint to net;
- net to endpoints;
- document to objects;
- source location to normalized object;
- hierarchical instance to referenced sheet.

Connectivity normalization must explicitly classify unresolved cases. A parser
record that is recognized but not yet connected should generate a diagnostic or
an explicit unresolved relation, not disappear from the graph.

### Initial connectivity rules

The first implementation will establish these rules and encode them in
fixtures:

- Wire segments joined by valid junctions are one local electrical connection.
- Same-sheet net labels connect matching local nets according to Altium's
  label semantics; the adapter must preserve the original spelling for display.
- Power and global objects use their Altium object semantics rather than being
  treated as ordinary text labels.
- A hierarchical sheet-symbol pin binds to the corresponding child-sheet port
  when the project reference and pin names/numbers resolve unambiguously.
- Repeated sheet instances receive distinct instance IDs even when they refer
  to the same source document.
- Buses are retained as grouped relations in v1. Scalar bus-member expansion
  is deferred until parser behavior and fixture expectations are established.
- No-connect markers suppress the corresponding unconnected-pin warning and do
  not create an electrical net.
- Ambiguous or unsupported bindings remain visible as diagnostics and are not
  guessed into a connected net.

The minimum binary format target is whatever version range the pinned
`altium-format` revision reads reliably. Phase 0 must record that range from
parser tests; a file outside it is rejected with an actionable diagnostic
rather than being presented as a trustworthy empty design.

## Cone semantics

A cone is a read-only exploration session with:

- a seed object, either a pin or a net;
- a current expansion frontier;
- a set of visible nodes and relations;
- a visited set of normalized IDs;
- an ordered expansion history;
- source-navigation metadata;
- an independent layout state.

The initial cone contains the seed and its immediate logical connections. An
expansion action is always initiated from a visible endpoint and adds one
logical boundary. The engine, not the UI, defines the boundary. Examples:

- pin -> its resolved net;
- net -> all directly connected pins and terminals;
- pin on a hierarchical sheet symbol -> the corresponding sheet boundary;
- sheet boundary -> the matching port or connected net in the referenced
  sheet;
- component terminal -> the component node and its other terminals only when
  the selected expansion mode explicitly permits component traversal.

The initial UI exposes pin-to-net and net-to-endpoint expansion only.
Component traversal is not implicit: a component is shown as the owner of its
pins, and expanding a component as a functional block is deferred. The engine
must represent the relation type so the UI can explain why a node was added.

Expansion is idempotent. Expanding an already visited endpoint does not
create duplicate graph nodes; it may return an `AlreadyExpanded` result that
lets the UI focus the existing branch. Cycles are expected and must not cause
unbounded traversal. The initial implementation provides undo by replaying the
ordered expansion history from the seed. This avoids reference-counting shared
nodes and makes branch ownership deterministic; a later optimization may use
persistent graph snapshots if performance requires it.

The engine returns a render-neutral graph or delta containing nodes, edges,
frontier endpoints, diagnostics, and source locations. The Rune layer decides
how to draw it.

## User experience

The first UI will contain:

- a project/document tree;
- source schematic tabs;
- independent cone tabs;
- a schematic canvas with pan, zoom, fit-to-content, and selection;
- a right-click menu for pins and nets;
- a cone canvas showing expanded nodes and frontier endpoints;
- source navigation from cone objects;
- a status area for parser and connectivity diagnostics.

The primary flow is:

```text
Open project
    -> select schematic document
    -> right-click pin or net
    -> Add to new cone view
    -> cone tab opens at seed
    -> select frontier endpoint
    -> Expand one level
    -> repeat or navigate to source
```

Source and cone tabs are preferred over a permanent split view. This preserves
space for the schematic, allows multiple independent cones, and matches the
user's stated workflow. A future split view can be added without changing the
core model.

The initial layout can use deterministic placement based on expansion depth
and relation type. A force-directed or sophisticated schematic-preserving
layout is deferred until real designs reveal the need.

The minimal source renderer must draw wires, junctions, component bodies,
pins, pin names/numbers, text labels, power objects, ports, and hierarchical
sheet symbols. Unsupported decorative primitives may use a visible placeholder
and diagnostic; they must not prevent connectivity inspection. The renderer
must preserve source coordinates sufficiently for source navigation, but does
not need pixel-perfect Altium visual fidelity in v1.

Projects and cone sessions are not persisted across application restarts in
v1. Loading builds a complete immutable model before publishing it to the UI.
The initial performance target is interactive loading and navigation for
projects with up to approximately 10,000 placed components; larger projects
must remain correct but may show an explicit loading/progress state until
incremental indexing is implemented.

## Loading and diagnostics

Project loading should be asynchronous from the UI perspective, but parsing
and model construction should remain synchronous and independently callable for
tests and CLI use. The loader will:

1. identify supported project and schematic files;
2. resolve project-relative references;
3. parse documents through the upstream format crate;
4. build the normalized model;
5. collect diagnostics with file and source locations;
6. publish a complete immutable model to the application state.

A failed document should not crash the process or silently produce an empty
project. The UI must distinguish fatal project errors, document-level errors,
and non-fatal unsupported-record diagnostics.

No file is modified during loading, rendering, or exploration.

## Testing strategy

The implementation will use layers of tests:

- parser-adapter tests for representative raw Altium records;
- normalized-model tests for IDs, indexes, provenance, and diagnostics;
- connectivity fixtures covering labels, power objects, hierarchy, buses,
  repeated sheets, dangling wires, and duplicate names;
- cone-engine unit tests for one-level expansion, idempotence, cycles, history,
  and source locations;
- serialized model or view-model tests for UI-facing behavior;
- Rune headless rendering or interaction tests where supported;
- manual acceptance tests using several real projects from different Altium
  versions.

Fixtures will be synthetic or redistribution-permitted files committed to the
repository. Proprietary user designs will be supplied locally for manual
acceptance testing and will not be committed. Each fixture will include an
expected connectivity description written in the normalized model's stable
labels and topology; where an Altium-generated netlist is available, it will be
used as an additional oracle. The fixture format must not rely only on visual
inspection.

The first milestone must establish a fixture corpus and a command or test
output that makes the resolved connectivity inspectable without Rune. This
reduces the risk of mistaking a rendering problem for a parser problem.

## Phased implementation

### Phase 0: workspace and feasibility

- Confirm the upstream workspace revision and Rune integration model.
- Create the workspace/application skeleton without implementing broad UI.
- Parse one representative binary `SchDoc` and inspect the records needed for
  connectivity.
- Record parser gaps and compatibility constraints.

### Phase 1: normalized read-only model

- Implement the adapter and stable IDs.
- Build document, component, pin, wire, and net indexes.
- Add structured diagnostics and fixture tests.
- Add a headless connectivity dump for debugging.

### Phase 2: cone engine

- Implement seed creation and one-boundary expansion.
- Add cycle handling, visited state, history, and source provenance.
- Test the engine independently of Rune.

### Phase 3: Rune viewer

- Implement project loading and document tabs.
- Render a minimal source schematic.
- Add right-click seed creation and cone tabs.
- Render cone nodes and frontier endpoints.
- Add expansion, source navigation, and diagnostics.

### Phase 4: workspace integration

- Decide which connectivity APIs are suitable for upstream contribution.
- Keep GUI dependencies optional for CLI builds.
- Add a thin viewer launcher only if it improves workflow without coupling the
  headless CLI.

## Technology decisions

- Rust workspace with library boundaries enforced by Cargo dependencies.
- `altium-format` behind an adapter rather than direct use throughout the app.
- Rune only in the viewer application layer.
- Read-only operation initially.
- Binary Altium schematic/project support first, with format coverage expanded
  only after fixtures demonstrate correctness.
- Stable IDs and source provenance throughout the normalized model.
- Deterministic, UI-independent cone traversal.

The remaining implementation choices, such as the precise Rune canvas API,
layout algorithm, and internal graph storage, are left to the builder unless
real parser behavior makes them user-visible decisions.
