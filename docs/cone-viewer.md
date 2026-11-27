# Cone Viewer

The cone viewer is a read-only desktop application for exploring schematic
connectivity one logical boundary at a time, instead of as one undifferentiated
net list or schematic render. It is built on the pre-release
[`anomalyco/rune`](https://github.com/anomalyco/rune) UI toolkit and currently
targets Linux only. It never modifies the files it opens.

Design rationale and the full connectivity/cone semantics are in
[`superpowers/specs/2026-11-09-altium-cone-viewer-design.md`](superpowers/specs/2026-11-09-altium-cone-viewer-design.md).
Current implementation status and known limitations are in
[`STATUS.md`](../STATUS.md) under "Schematic Cone Viewer".

## Running it

```bash
cargo run -p altium-cone-viewer -- path/to/design.PrjPcb
cargo run -p altium-cone-viewer -- path/to/sheet.SchDoc
```

The first command-line argument must be a `.PrjPcb` project (all referenced
`.SchDoc` sheets are loaded and merged into one connectivity model) or a
single `.SchDoc` file. If the argument is missing, unsupported, or fails to
parse, the window still opens with the error shown in the status bar rather
than silently showing an empty project.

## Workflow

1. **Open a project.** Each schematic document gets its own "Source" tab,
   opened automatically on load.
2. **Inspect the source schematic.** Each row in a source tab is one object
   (component, pin, wire, net label, power object, port, sheet symbol,
   junction, no-connect). Rows for records the connectivity model doesn't
   understand yet are labeled "unsupported" rather than being omitted.
3. **Start a cone from a pin.** Click a pin row to open a new cone seeded at
   that pin directly, or right-click it for a context menu with the same
   "Add to new cone view" action. Either way, a new "Cone" tab opens.
4. **Read the cone graph.** The cone tab draws the cone as boxes connected by
   lines, laid out left-to-right by distance from the seed (modeled on
   Microchip Libero's Netlist Viewer "Logical Cone" view): a box is either an
   **endpoint** (a pin, label, power object, port, or hierarchical sheet
   entry) or a **net**. A line between two boxes is colored by relation kind
   (wire, label, power, hierarchy) and is:
   - **solid** once every box it touches is itself fully expanded;
   - **dashed** while either side still has connections not yet pulled into
     the view — exactly Libero's "partially connected net" convention.
5. **Expand the cone one boundary at a time.** Click a dashed (frontier) box
   to expand exactly one logical boundary from it:
   - a pin box expands to its resolved net;
   - a net box expands to every directly connected pin, label, power object,
     port, or sheet-entry endpoint on that net.

   Expansion never auto-traverses an entire design or walks through a
   component from one pin to another — that is deferred by design (see the
   design doc's "Cone semantics" section). Re-expanding an already-expanded
   node is a no-op; it will not create duplicate nodes. Click a solid
   (already-settled) box to jump to its location in the source tab instead.
6. **Pan and zoom the cone canvas.** Drag to pan; use the `-`/`100%`/`+`
   buttons above the canvas to zoom (the percentage button resets to 100%).
7. **Switch tabs.** Click any tab in the tab bar (source or cone) to make it
   active.
8. **Open more cones.** Cones are independent — each has its own seed,
   history, and frontier. Opening a new cone from a different pin or net does
   not affect existing cone tabs.
9. **Read diagnostics.** The status bar and each cone's diagnostics count
   surface anything the connectivity model could not resolve (unconnected
   pins, ambiguous hierarchical sheet-entry bindings, retained-but-ungrouped
   buses, and so on) instead of silently guessing or dropping the record.

## Current limitations

- The **source** tab still renders as a scrollable row list, not a geometric
  pan/zoom schematic canvas — unlike the cone tab, there is no visual
  wire/pin layout for the source schematic yet.
- Edges in the cone graph are straight lines between box anchors, not routed
  around other boxes; a busy cone can have crossing lines.
- Only pin rows in the **source** tab currently offer "Add to new cone view",
  even though net-bearing rows (labels, power objects, ports) are supported
  by the underlying command.
- The application state already supports undoing a cone expansion and
  closing a tab, but the current UI does not yet expose controls for either
  — there is no undo button or close button. (Jumping from a cone node to
  its source location is now wired: click a solid, already-expanded box.)
- Repeated sheet-symbol instances that reference the same child `.SchDoc`
  collapse to one document identity instead of distinct per-instance nets.
- Projects and cone sessions are not persisted across restarts.

See [`STATUS.md`](../STATUS.md) for the complete, current list.

## Inspecting connectivity without the GUI

The same normalized connectivity model backs a headless CLI command, useful
for scripting or environments without a display:

```bash
altium nets design.PrjPcb
altium nets design.PrjPcb --format json
```

This reports document, component, pin, endpoint, and net counts plus the
diagnostic count, without opening any window.
