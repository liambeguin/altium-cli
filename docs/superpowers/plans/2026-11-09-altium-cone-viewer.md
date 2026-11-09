# Altium Cone Viewer Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a reusable schematic-connectivity/cone engine to the
`altium-cli` workspace and a separate Linux Rune desktop viewer that explores
Altium designs without coupling parsing, topology, or UI code.

**Architecture:** Add `altium-connectivity` as a library crate that consumes
the existing public `altium-format::api::SchDocSheet` and `Project` APIs and
produces stable application-owned IDs, source locations, diagnostics, and
net indexes. Add `altium-cone-engine` as a UI-independent state machine over
that model. Add `altium-cone-viewer` as a separate Rune binary under the
workspace; it owns file dialogs, tabs, canvas interaction, and rendering but
never interprets raw Altium records.

**Tech Stack:** Rust 1.85, Cargo workspace resolver 2, existing
`altium-format` 0.2 APIs, `altium-format-types` domain types, Rune from
`https://github.com/anomalyco/rune` pinned to a reviewed revision, and the
existing SVG/recording renderer only where it reduces duplicate schematic
rendering work.

**Spec:** `docs/superpowers/specs/2026-11-09-altium-cone-viewer-design.md`

## Global Constraints

- The first runtime target is Linux; library crates must not use Linux-only
  APIs.
- The viewer is read-only; opening and exploring files must not modify them.
- `altium-format` is consumed through an adapter and its private parser types
  must not leak into downstream public APIs.
- Stable opaque IDs, not display names, identify documents, components, pins,
  nets, endpoints, and source objects.
- v1 connectivity covers wires, junctions, net labels, power/global objects,
  hierarchical ports/sheet entries, repeated sheet instances, and no-connect
  markers; scalar bus-member expansion is deferred.
- v1 cone expansion is pin-to-net and net-to-endpoint only; component traversal
  is not implicit.
- Unsupported or ambiguous records produce explicit diagnostics or hard errors;
  they are never silently discarded.
- Do not add raw/opaque format retention or bypass `assert_all_consumed()`.
- Use `Coord`/`CoordPoint` and other existing domain types instead of raw
  primitive replacements.
- Fixture-dependent and property tests remain behind existing feature gates;
  do not run them unless explicitly requested by the repository instructions.
- `STATUS.md` is updated after each implementation commit.
- Each logical task ends with an atomic commit using imperative kernel-style
  subject text and the required Claude attribution line.

## Review Focus

- A pin located at a wire endpoint must resolve to the expected net, while a
  no-connect marker must prevent false connectivity; test in
  `altium-connectivity`.
- Two identically named labels in different sheet instances must not collapse
  distinct instance-local nets; test in hierarchy normalization.
- A hierarchical sheet entry must bind only to an unambiguous child port and
  otherwise report a diagnostic; test in project loading.
- Shared nodes reached through two cone branches must remain unique and undo
  must replay to the same graph; test in `altium-cone-engine`.
- Unsupported Rune/platform initialization or parser failures must reach the UI
  as an error state instead of an empty design; test application
  state/loading.

---

## File Map

### Workspace files

- Modify: `Cargo.toml` only if the existing `crates/*` workspace glob cannot
  discover a new package; do not add a GUI dependency to `crates/altium-cli`.
- Modify: `STATUS.md` — record the new crates, tested scope, and known limits.
- Create: `docs/superpowers/specs/2026-11-09-altium-cone-viewer-design.md` — the
  approved design copied into the implementation repository.
- Create: `docs/superpowers/plans/2026-11-09-altium-cone-viewer.md` — this plan.

### `altium-connectivity`

- Create: `crates/altium-connectivity/Cargo.toml` — depend on
  `altium-format`, `altium-format-types`, `thiserror`, and only small graph/
  collection dependencies justified by the implementation.
- Create: `crates/altium-connectivity/src/lib.rs` — public exports and crate
  documentation.
- Create: `crates/altium-connectivity/src/ids.rs` — opaque newtype IDs.
- Create: `crates/altium-connectivity/src/model.rs` — normalized design,
  document, component, pin, endpoint, net, relation, and source-location
  types.
- Create: `crates/altium-connectivity/src/diagnostics.rs` — structured
  warnings/errors with document and source context.
- Create: `crates/altium-connectivity/src/adapter.rs` — conversion from
  `SchDocSheet` and `Project` to the normalized model.
- Create: `crates/altium-connectivity/src/topology.rs` — coordinate and label
  indexing, net construction, hierarchy binding, and bus/no-connect policy.
- Create: `crates/altium-connectivity/tests/model.rs` — fixture-free unit tests
  using the public model/build-input helpers.

### `altium-cone-engine`

- Create: `crates/altium-cone-engine/Cargo.toml` — depend on
  `altium-connectivity`, `thiserror`, and no UI or parser crate.
- Create: `crates/altium-cone-engine/src/lib.rs` — public engine API.
- Create: `crates/altium-cone-engine/src/state.rs` — `ConeState`, expansion
  history, frontier, visited IDs, and deterministic replay/undo.
- Create: `crates/altium-cone-engine/src/view.rs` — render-neutral node/edge/
  frontier deltas and relation labels.
- Create: `crates/altium-cone-engine/tests/expansion.rs` — branching, cycles,
  idempotence, undo, and source-provenance tests.

### `altium-viewer-core`

- Create: `crates/altium-viewer-core/Cargo.toml` — depend on
  `altium-connectivity`, `altium-cone-engine`, and `altium-format` only for
  loading at the adapter boundary.
- Create: `crates/altium-viewer-core/src/lib.rs` — application state exports.
- Create: `crates/altium-viewer-core/src/loader.rs` — project/document loading,
  relative-path resolution, and structured loading diagnostics.
- Create: `crates/altium-viewer-core/src/state.rs` — project state, source tabs,
  cone tabs, active selection, and command dispatch.
- Create: `crates/altium-viewer-core/src/source_scene.rs` — UI-neutral source
  schematic scene derived from normalized objects and source coordinates.
- Create: `crates/altium-viewer-core/tests/loading.rs` — blank-project and
  path-resolution tests without proprietary files.

### `altium-cone-viewer`

- Create: `crates/altium-cone-viewer/Cargo.toml` — depend on
  `altium-viewer-core`, Rune, and the minimum platform/windowing dependencies;
  keep this package out of `altium-cli` dependencies.
- Create: `crates/altium-cone-viewer/src/main.rs` — Rune application startup and
  top-level error reporting.
- Create: `crates/altium-cone-viewer/src/app.rs` — Rune event loop, command
  dispatch, and application state binding.
- Create: `crates/altium-cone-viewer/src/layout.rs` — project tree, tabs,
  toolbar, status/diagnostic area, and canvas regions.
- Create: `crates/altium-cone-viewer/src/source_view.rs` — source schematic
  scene rendering and hit-testing.
- Create: `crates/altium-cone-viewer/src/cone_view.rs` — cone graph rendering,
  frontier actions, and expansion selection.
- Create: `crates/altium-cone-viewer/src/context_menu.rs` — pin/net context
  actions for creating a cone tab.

---

### Task 1: Record the approved design and establish workspace scaffolding

**Files:**
- Create: `docs/superpowers/specs/2026-11-09-altium-cone-viewer-design.md`
- Modify: `STATUS.md`
- Test: `cargo metadata --no-deps`

**Interfaces:**
- Consumes: the approved design in the parent planning workspace.
- Produces: a clean workspace branch with documentation in-repo and no GUI
  dependency added to the existing CLI.

- [ ] **Step 1: Add the approved design document**

  Copy the approved design without changing its scope. Ensure it states Rune
  is `anomalyco/rune`, Linux is the first target, the parser is isolated, v1
  bus/component traversal limits are explicit, and fixtures cannot contain
  proprietary designs.

- [ ] **Step 2: Validate workspace metadata**

  Run `cargo metadata --no-deps` and verify the existing `crates/*` glob will
  discover new crates without changing the current CLI package dependencies.

- [ ] **Step 3: Update `STATUS.md`**

  Add a dated “Cone viewer” entry naming the planned crates and explicitly
  marking implementation as in progress.

- [ ] **Step 4: Commit the documentation/scaffolding change**

  ```bash
  git add STATUS.md docs/superpowers/specs
  git commit -m "docs: define schematic cone viewer architecture"
  ```

  End the commit message with:
  `Co-Authored-By: Claude Code <noreply@anthropic.com>`.

### Task 2: Add normalized connectivity model types

**Files:**
- Create: `crates/altium-connectivity/Cargo.toml`
- Create: `crates/altium-connectivity/src/lib.rs`
- Create: `crates/altium-connectivity/src/ids.rs`
- Create: `crates/altium-connectivity/src/model.rs`
- Create: `crates/altium-connectivity/src/diagnostics.rs`
- Test: `crates/altium-connectivity/tests/model.rs`

**Interfaces:**
- Produces `Design`, `Document`, `Component`, `Pin`, `Endpoint`, `Net`,
  `Relation`, `SourceLocation`, `Diagnostic`, and opaque ID types.
- `Design::document(&self, id: DocumentId) -> Option<&Document>`.
- `Design::net(&self, id: NetId) -> Option<&Net>`.
- `Design::endpoint(&self, id: EndpointId) -> Option<&Endpoint>`.
- `Net::endpoints(&self) -> &[EndpointId]`.
- `Endpoint::location(&self) -> CoordPoint`.

- [ ] **Step 1: Write model tests**

  Assert that IDs with identical underlying allocation order remain distinct
  across object kinds, model lookups reject unknown IDs, and all normalized
  objects retain a `SourceLocation` with document and coordinate information.

- [ ] **Step 2: Run the targeted tests and verify failure**

  Run `cargo test -p altium-connectivity --test model`.
  Expected: FAIL because the new crate and model types do not exist.

- [ ] **Step 3: Implement the model**

  Use private allocation counters or `slotmap` keys behind opaque public
  newtypes. Keep display labels separate from identity. Use existing
  `CoordPoint`, `Coord`, pin/electrical enums, and source record identifiers
  where available. Make collection accessors immutable and deterministic.

- [ ] **Step 4: Run the targeted tests**

  Run `cargo test -p altium-connectivity --test model`.
  Expected: PASS with zero warnings.

- [ ] **Step 5: Commit**

  ```bash
  git add Cargo.toml crates/altium-connectivity
  git commit -m "feat: add normalized schematic connectivity model"
  ```

### Task 3: Adapt `SchDocSheet` into the normalized model

**Files:**
- Create: `crates/altium-connectivity/src/adapter.rs`
- Create: `crates/altium-connectivity/src/topology.rs`
- Modify: `crates/altium-connectivity/src/lib.rs`
- Modify: `crates/altium-connectivity/src/model.rs`
- Test: `crates/altium-connectivity/tests/model.rs`

**Interfaces:**
- `pub fn design_from_sheet(
      document: DocumentId,
      path: &Path,
      sheet: &altium_format::api::SchDocSheet,
  ) -> Result<Design, BuildError>` for one sheet.
- `pub struct ProjectInput` containing project settings and ordered
  `(DocumentId, PathBuf, SchDocSheet)` entries for hierarchy resolution.
- `pub fn build_project(input: ProjectInput) -> Result<Design, BuildError>`.
- `pub struct BuildInput` for fixture-free topology tests containing typed
  components, pins, wires, labels, power objects, ports, sheet entries,
  junctions, and no-connect markers.
- `pub fn build_design(input: BuildInput) -> Result<Design, BuildError>`.
- `pub enum RelationKind { Wire, Label, Power, Hierarchy, Bus, Component }`.
- `pub struct BuildError` with source document, object identity, and a clear
  reason for ambiguity or invalid topology.

- [ ] **Step 1: Add failing topology tests**

  Add typed input tests for:

  - a pin at a wire endpoint resolving to one net;
  - separate coincident-looking objects without a junction remaining separate
    where the input semantics require it;
  - a no-connect marker not producing a net endpoint;
  - equal labels connecting local net groups;
  - buses retained as grouped relations rather than scalar members;
  - ambiguous hierarchy producing a diagnostic/error rather than a guess.

- [ ] **Step 2: Run the topology tests**

  Run `cargo test -p altium-connectivity --test model`.
  Expected: FAIL with missing adapter/topology functions.

- [ ] **Step 3: Implement the adapter**

  Convert the public `SchDocSheet` tree: component children become component
  pins; sheet objects become source objects; all coordinates remain typed.
  Preserve unique IDs and deterministic fallback IDs only when the parser API
  has already assigned them. Never expose `SchRecord` in the public API.

- [ ] **Step 4: Implement topology construction**

  Index typed wire vertices, pin terminals, labels, power objects, ports, sheet
  entries, junctions, and no-connect locations. Union only the connections
  authorized by the v1 rules. Resolve hierarchical sheet-entry/port bindings
  by referenced path and unambiguous name. Preserve unresolved/unsupported
  relations as diagnostics. Do not use fuzzy name matching.

- [ ] **Step 5: Run tests and inspect diagnostics**

  Run `cargo test -p altium-connectivity --test model`.
  Expected: PASS. Run `cargo clippy -p altium-connectivity -- -D warnings`.
  Expected: PASS.

- [ ] **Step 6: Commit**

  ```bash
  git add crates/altium-connectivity
  git commit -m "feat: build normalized schematic connectivity"
  ```

### Task 4: Add project loading and headless connectivity inspection

**Files:**
- Modify: `Cargo.toml`
- Create: `crates/altium-viewer-core/Cargo.toml`
- Create: `crates/altium-viewer-core/src/lib.rs`
- Create: `crates/altium-viewer-core/src/loader.rs`
- Create: `crates/altium-viewer-core/src/source_scene.rs`
- Create: `crates/altium-viewer-core/tests/loading.rs`
- Modify: `STATUS.md`

**Interfaces:**
- `pub fn load_project(path: &Path) -> Result<LoadedProject, LoadError>`.
- `pub struct LoadedProject { pub project_path: PathBuf, pub design: Arc<Design>,
  pub diagnostics: Vec<Diagnostic>, pub documents: Vec<LoadedDocument> }`.
- `pub struct LoadedDocument { pub path: PathBuf, pub id: DocumentId,
  pub scene: SourceScene }`.
- `pub fn connectivity_summary(project: &LoadedProject) -> ConnectivitySummary`.

- [ ] **Step 1: Write loading tests**

  Test a temporary blank `.PrjPcb` with no documents, relative document-path
  normalization, missing referenced documents, and parser errors. Assert that
  failures carry the path and that a failed document cannot become an empty
  successful document.

- [ ] **Step 2: Run tests to verify failure**

  Run `cargo test -p altium-viewer-core --test loading`.
  Expected: FAIL because the crate and loader are absent.

- [ ] **Step 3: Implement `load_project`**

  Call `AltiumProject::open`, `project()`, and `document_paths()`. Resolve paths
  relative to the project directory, accept direct `.SchDoc` loading for a
  single-document workflow, parse through `SchDoc::open`, call `sheet()`,
  assemble a `ProjectInput`, and call `build_project` so hierarchy resolution
  sees all document instances. Attach path context to every fallible operation
  and return structured document-level diagnostics.

- [ ] **Step 4: Implement `SourceScene` and the headless summary**

  Represent source components, pins, wires, labels, ports, sheet symbols,
  junctions, and no-connects as UI-neutral scene objects. Add a deterministic
  text/JSON summary for debugging without Rune; do not add a CLI command yet.

- [ ] **Step 5: Run tests and checks**

  Run `cargo test -p altium-viewer-core --test loading` and
  `cargo clippy -p altium-viewer-core -- -D warnings`.
  Expected: PASS.

- [ ] **Step 6: Commit**

  ```bash
  git add Cargo.toml crates/altium-viewer-core STATUS.md
  git commit -m "feat: load projects into a headless design model"
  ```

### Task 5: Implement the UI-independent cone engine

**Files:**
- Create: `crates/altium-cone-engine/Cargo.toml`
- Create: `crates/altium-cone-engine/src/lib.rs`
- Create: `crates/altium-cone-engine/src/state.rs`
- Create: `crates/altium-cone-engine/src/view.rs`
- Create: `crates/altium-cone-engine/tests/expansion.rs`

**Interfaces:**
- `pub struct ConeState`.
- `pub fn ConeState::new(design: Arc<Design>, seed: Seed) -> Result<Self, ConeError>`.
- `pub fn ConeState::expand(&mut self, endpoint: EndpointId)
  -> Result<ExpansionResult, ConeError>`.
- `pub fn ConeState::undo(&mut self) -> Result<(), ConeError>`.
- `pub fn ConeState::view(&self) -> ConeView`.
- `pub enum Seed { Pin(PinId), Net(NetId) }`.
- `pub struct ConeView { pub nodes: Vec<ConeNode>, pub edges: Vec<ConeEdge>,
  pub frontier: Vec<EndpointId>, pub diagnostics: Vec<Diagnostic> }`.

- [ ] **Step 1: Write failing engine tests**

  Build small in-memory designs and assert seed creation, one-level expansion,
  net-to-endpoint fanout, idempotence, cycles, shared-node branches, ordered
  history, undo replay, and source-location propagation.

- [ ] **Step 2: Run tests to verify failure**

  Run `cargo test -p altium-cone-engine --test expansion`.
  Expected: FAIL because the crate and engine API are absent.

- [ ] **Step 3: Implement deterministic state/replay**

  Store the seed and an ordered expansion command list. Rebuild the visible
  graph from the seed plus commands after undo. Treat an already expanded
  endpoint as a stable focus result rather than adding duplicates. Keep
  relation kinds and diagnostics in the view output.

- [ ] **Step 4: Run tests and checks**

  Run `cargo test -p altium-cone-engine --test expansion` and
  `cargo clippy -p altium-cone-engine -- -D warnings`.
  Expected: PASS.

- [ ] **Step 5: Commit**

  ```bash
  git add Cargo.toml crates/altium-cone-engine
  git commit -m "feat: add deterministic cone expansion engine"
  ```

### Task 6: Add viewer-core tabs, commands, and source hit-testing

**Files:**
- Modify: `crates/altium-viewer-core/src/lib.rs`
- Create: `crates/altium-viewer-core/src/state.rs`
- Modify: `crates/altium-viewer-core/src/source_scene.rs`
- Create: `crates/altium-viewer-core/tests/state.rs`

**Interfaces:**
- `pub enum Tab { Source(DocumentId), Cone(ConeId) }`.
- `pub enum Command { AddNewCone(Seed), Expand(EndpointId), UndoExpansion,
  FocusSource(SourceLocation), CloseTab(TabId) }`.
- `pub struct AppState` with immutable `Arc<LoadedProject>`, source tabs, cone
  states, active tab, and selection.
- `pub fn AppState::dispatch(&mut self, command: Command) -> Result<Effect, AppError>`.
- `pub fn AppState::context_actions(&self, object: SourceObjectId)
  -> Vec<ContextAction>`.

- [ ] **Step 1: Write command/state tests**

  Assert right-clicking a pin or net offers `AddNewCone`, dispatch creates a
  separate cone tab, each cone has independent state, `Expand` changes only the
  active cone, and `FocusSource` selects the original source location.

- [ ] **Step 2: Run tests to verify failure**

  Run `cargo test -p altium-viewer-core --test state`.
  Expected: FAIL because tab and command state are absent.

- [ ] **Step 3: Implement state and command dispatch**

  Keep command handling independent of Rune. Return effects/view updates rather
  than mutating a widget. Ensure errors preserve the active tab and do not
  replace a valid design with an empty fallback.

- [ ] **Step 4: Run tests and commit**

  Run `cargo test -p altium-viewer-core --test state` and
  `cargo clippy -p altium-viewer-core -- -D warnings`.
  Expected: PASS.

  ```bash
  git add crates/altium-viewer-core
  git commit -m "feat: add viewer tabs and cone commands"
  ```

### Task 7: Scaffold the Rune desktop application

**Files:**
- Create: `crates/altium-cone-viewer/Cargo.toml`
- Create: `crates/altium-cone-viewer/src/main.rs`
- Create: `crates/altium-cone-viewer/src/app.rs`
- Create: `crates/altium-cone-viewer/src/layout.rs`
- Test: `cargo check -p altium-cone-viewer`

**Interfaces:**
- `fn main() -> Result<(), ViewerError>`.
- `struct RuneApp` owns `AppState` and maps Rune events to `Command`.
- `fn build_layout(state: &AppState) -> RuneView` (using the actual Rune API
  after verifying the pinned revision's examples).

- [ ] **Step 1: Verify the pinned Rune revision and examples**

  Add the dependency using the exact upstream revision that builds on Linux.
  Confirm the minimal window, event, layout, and custom drawing APIs before
  writing feature UI. Do not make the rest of the workspace depend on Rune.

- [ ] **Step 2: Add the minimal startup check**

  Create a Rune app that opens a window, renders a static root layout, and
  exits cleanly through the normal event loop. Run `cargo check -p
  altium-cone-viewer`; expected: PASS.

- [ ] **Step 3: Implement the workspace layout**

  Render the project tree, source/cone tab strip, toolbar/status area, and a
  canvas region. Bind visible errors and diagnostics to the status area. Keep
  all layout and colors in the viewer crate.

- [ ] **Step 4: Commit**

  ```bash
  git add Cargo.toml crates/altium-cone-viewer
  git commit -m "feat: scaffold Rune cone viewer"
  ```

### Task 8: Render source schematics and cone graphs

**Files:**
- Create: `crates/altium-cone-viewer/src/source_view.rs`
- Create: `crates/altium-cone-viewer/src/cone_view.rs`
- Create: `crates/altium-cone-viewer/src/context_menu.rs`
- Modify: `crates/altium-cone-viewer/src/app.rs`
- Modify: `crates/altium-cone-viewer/src/layout.rs`
- Test: `cargo check -p altium-cone-viewer`

**Interfaces:**
- `fn render_source_scene(scene: &SourceScene, selection: Option<SourceObjectId>,
  canvas: &mut RuneCanvas)`.
- `fn render_cone(view: &ConeView, selection: Option<EndpointId>,
  canvas: &mut RuneCanvas)`.
- `fn context_menu_for(action_set: &[ContextAction]) -> RuneContextMenu`.
- `fn hit_test_source(scene: &SourceScene, point: RunePoint)
  -> Option<SourceObjectId>`.

- [ ] **Step 1: Implement source scene rendering**

  Draw wires, junctions, component bodies, pins, pin names/numbers, net labels,
  power objects, ports, and sheet symbols using the source coordinates. Add
  pan/zoom and fit-to-content. Represent unsupported decorative objects with a
  visible diagnostic placeholder rather than silently omitting them.

- [ ] **Step 2: Implement source hit-testing and context actions**

  Hit-test pins before component bodies, then net-bearing source objects. A
  right-click pin or net must offer “Add to new cone view”; selecting it must
  dispatch `Command::AddNewCone` and open a new tab.

- [ ] **Step 3: Implement cone rendering**

  Use deterministic depth/relation placement. Draw seed/current boundary in a
  distinct style, unexpanded frontier endpoints as actionable handles, and
  relation labels for wire/label/power/hierarchy edges. Clicking a frontier
  handle dispatches one `Expand` command only.

- [ ] **Step 4: Verify interactively**

  Run the viewer on a valid local binary `.SchDoc` or `.PrjPcb`, create a cone
  from a pin/net, expand two levels, switch source/cone tabs, and use source
  navigation. Record any unsupported input as a diagnostic. Do not commit
  proprietary fixtures.

- [ ] **Step 5: Commit**

  ```bash
  git add crates/altium-cone-viewer
  git commit -m "feat: render source and cone views"
  ```

### Task 9: Add optional headless connectivity command and final integration

**Files:**
- Modify: `crates/altium-cli/Cargo.toml`
- Modify: `crates/altium-cli/src/main.rs`
- Create: `crates/altium-cli/src/connectivity.rs`
- Modify: `README.md`
- Modify: `STATUS.md`
- Test: `crates/altium-cli/src/connectivity.rs`

**Interfaces:**
- Add `altium nets <path> [--format text|json]` as a headless command using
  `altium-connectivity`; it must not depend on Rune.
- `fn render_connectivity_summary(summary: &ConnectivitySummary,
  format: OutputFormat) -> anyhow::Result<String>`.

- [ ] **Step 1: Add CLI tests**

  Test stable text/JSON output for a fixture-free in-memory summary and a
  parser error with path context. Gate any real-file fixture test behind
  `test-fixtures`.

- [ ] **Step 2: Implement the command**

  Add only the reusable connectivity dependency to the CLI. Reuse the same
  project loader/adapter logic without importing viewer widgets or Rune.

- [ ] **Step 3: Run targeted checks**

  Run `cargo test -p altium-cli connectivity` and
  `cargo clippy -p altium-cli -- -D warnings`.
  Expected: PASS.

- [ ] **Step 4: Update documentation and status**

  Document the new headless command and clearly state that `altium-cli` stays
  headless while the Rune viewer is a separate package.

- [ ] **Step 5: Commit**

  ```bash
  git add crates/altium-cli README.md STATUS.md
  git commit -m "feat: expose schematic connectivity from the CLI"
  ```

### Task 10: Verify the branch and complete independent review

**Files:**
- Modify: any files required by review findings only.

- [ ] **Step 1: Run formatting and default tests**

  Run `cargo fmt --all -- --check` and `cargo test --workspace`.
  Expected: formatting passes; default tests pass or any pre-existing fixture
  failures are explicitly reported without weakening tests.

- [ ] **Step 2: Run static checks**

  Run `cargo clippy --workspace --all-targets -- -D warnings` and the repository's
  validation command for the changed scope. Do not run fixture/proptest suites
  unless the user explicitly requests them.

- [ ] **Step 3: Check forbidden parser shortcuts**

  Search changed files for `opaque`, `raw_payload`, `unknown_bytes`, `unparsed`,
  `skip_known`, and `ignore_remaining`. Remove any new parser escape hatch and
  verify that all fallible parsing boundaries retain context.

- [ ] **Step 4: Request an independent completeness review**

  Have a fresh reviewer inspect the complete branch against
  `AGENTS.md`, `CLAUDE.md`, and the approved design. Fix all confirmed issues
  in a follow-up atomic commit.

- [ ] **Step 5: Report final status**

  Include the worktree path, commits, tests run, tests skipped by repository
  instruction, Rune revision, parser limitations, and any manual viewer checks.
