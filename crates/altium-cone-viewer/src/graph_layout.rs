//! Pure, Rune-independent layout for rendering a [`ConeView`] as a node/edge
//! graph: BFS column depth from the seed, stable row order within a column,
//! and the solid/dashed edge convention borrowed from Microchip's Libero
//! Netlist Viewer (a net/edge is dashed while either endpoint it touches is
//! still an unexpanded frontier node).

use std::collections::{HashMap, HashSet, VecDeque};

use altium_cone_engine::{ConeNode, ConeTarget, ConeView};
use altium_connectivity::RelationKind;

pub const BOX_WIDTH: f32 = 200.0;
pub const BOX_HEIGHT: f32 = 60.0;
const COLUMN_GAP: f32 = 96.0;
const ROW_GAP: f32 = 20.0;
const CANVAS_PADDING: f32 = 24.0;

#[derive(Clone, Debug, PartialEq)]
pub struct PositionedNode {
    pub node: ConeNode,
    pub x: f32,
    pub y: f32,
    pub frontier: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PositionedEdge {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub relation: RelationKind,
    pub dashed: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphLayout {
    pub nodes: Vec<PositionedNode>,
    pub edges: Vec<PositionedEdge>,
    pub width: f32,
    pub height: f32,
}

/// A stable, hashable identity for a [`ConeNode`]/[`ConeTarget`], since neither derives `Hash`.
type NodeKey = (u8, u64);

fn node_key(node: &ConeNode) -> NodeKey {
    match node {
        ConeNode::Endpoint(id) => (0, id.raw()),
        ConeNode::Net(id) => (1, id.raw()),
    }
}

fn target_key(target: &ConeTarget) -> NodeKey {
    match target {
        ConeTarget::Endpoint(id) => (0, id.raw()),
        ConeTarget::Net(id) => (1, id.raw()),
    }
}

/// Index into the `rune::tok::accent` palette for a relation kind, so every edge colored by
/// relation uses the same fixed color regardless of render order.
pub fn relation_kind_index(relation: RelationKind) -> usize {
    match relation {
        RelationKind::Wire => 0,
        RelationKind::Label => 1,
        RelationKind::Power => 2,
        RelationKind::Hierarchy => 3,
        RelationKind::Bus => 4,
        RelationKind::Component => 5,
    }
}

/// Lays `view` out left-to-right by BFS depth from the seed (always `view.nodes[0]`, a true
/// invariant of `ConeState::view()`, which pushes the seed before any expansion-added node).
pub fn layout_cone(view: &ConeView) -> GraphLayout {
    let Some(seed) = view.nodes.first() else {
        return GraphLayout::default();
    };

    let mut adjacency: HashMap<NodeKey, Vec<NodeKey>> = HashMap::new();
    for edge in &view.edges {
        let a = node_key(&edge.from);
        let b = node_key(&edge.to);
        adjacency.entry(a).or_default().push(b);
        adjacency.entry(b).or_default().push(a);
    }

    let seed_key = node_key(seed);
    let mut depth: HashMap<NodeKey, usize> = HashMap::new();
    depth.insert(seed_key, 0);
    let mut queue = VecDeque::new();
    queue.push_back(seed_key);
    while let Some(current) = queue.pop_front() {
        let current_depth = depth[&current];
        for &neighbor in adjacency.get(&current).into_iter().flatten() {
            if let std::collections::hash_map::Entry::Vacant(entry) = depth.entry(neighbor) {
                entry.insert(current_depth + 1);
                queue.push_back(neighbor);
            }
        }
    }

    // A node unreachable from the seed should not happen given how `ConeState` builds history,
    // but never silently drop it from the view: place it one column past the deepest reached one.
    let max_reached_depth = depth.values().copied().max().unwrap_or(0);
    for node in &view.nodes {
        depth.entry(node_key(node)).or_insert(max_reached_depth + 1);
    }

    let frontier_keys: HashSet<NodeKey> = view.frontier.iter().map(target_key).collect();

    let mut columns: HashMap<usize, Vec<&ConeNode>> = HashMap::new();
    for node in &view.nodes {
        columns.entry(depth[&node_key(node)]).or_default().push(node);
    }

    let max_col = columns.keys().copied().max().unwrap_or(0);
    let mut position_of: HashMap<NodeKey, (f32, f32)> = HashMap::new();
    let mut nodes = Vec::with_capacity(view.nodes.len());
    let mut max_rows = 0usize;
    for col in 0..=max_col {
        let Some(mut nodes_in_col) = columns.remove(&col) else {
            continue;
        };
        nodes_in_col.sort_by_key(|node| node_key(node));
        max_rows = max_rows.max(nodes_in_col.len());
        for (row, node) in nodes_in_col.into_iter().enumerate() {
            let x = CANVAS_PADDING + col as f32 * (BOX_WIDTH + COLUMN_GAP);
            let y = CANVAS_PADDING + row as f32 * (BOX_HEIGHT + ROW_GAP);
            let key = node_key(node);
            position_of.insert(key, (x, y));
            nodes.push(PositionedNode {
                node: node.clone(),
                x,
                y,
                frontier: frontier_keys.contains(&key),
            });
        }
    }

    let mut seen_pairs: HashSet<(NodeKey, NodeKey)> = HashSet::new();
    let mut edges = Vec::new();
    for edge in &view.edges {
        let a = node_key(&edge.from);
        let b = node_key(&edge.to);
        let (Some(&pos_a), Some(&pos_b)) = (position_of.get(&a), position_of.get(&b)) else {
            continue;
        };
        let pair_key = if a <= b { (a, b) } else { (b, a) };
        if !seen_pairs.insert(pair_key) {
            continue;
        }
        let (from, to) = anchor_points(pos_a, pos_b);
        edges.push(PositionedEdge {
            from,
            to,
            relation: edge.relation,
            dashed: frontier_keys.contains(&a) || frontier_keys.contains(&b),
        });
    }

    let width = CANVAS_PADDING * 2.0 + (max_col + 1) as f32 * BOX_WIDTH + max_col as f32 * COLUMN_GAP;
    let height = if max_rows == 0 {
        CANVAS_PADDING * 2.0 + BOX_HEIGHT
    } else {
        CANVAS_PADDING * 2.0 + max_rows as f32 * BOX_HEIGHT + (max_rows - 1) as f32 * ROW_GAP
    };

    GraphLayout {
        nodes,
        edges,
        width,
        height,
    }
}

/// A straight line between two boxes: side-to-side between different columns, top/bottom within
/// the same column. No routing around intervening boxes.
fn anchor_points(a: (f32, f32), b: (f32, f32)) -> ([f32; 2], [f32; 2]) {
    if (a.0 - b.0).abs() < f32::EPSILON {
        let (top, bottom) = if a.1 <= b.1 { (a, b) } else { (b, a) };
        let from = [top.0 + BOX_WIDTH / 2.0, top.1 + BOX_HEIGHT];
        let to = [bottom.0 + BOX_WIDTH / 2.0, bottom.1];
        (from, to)
    } else {
        let (left, right) = if a.0 < b.0 { (a, b) } else { (b, a) };
        let from = [left.0 + BOX_WIDTH, left.1 + BOX_HEIGHT / 2.0];
        let to = [right.0, right.1 + BOX_HEIGHT / 2.0];
        (from, to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use altium_cone_engine::ConeEdge;
    use altium_connectivity::{EndpointId, NetId};

    fn endpoint(raw: u64) -> ConeNode {
        ConeNode::Endpoint(EndpointId::from_raw(raw))
    }

    fn net(raw: u64) -> ConeNode {
        ConeNode::Net(NetId::from_raw(raw))
    }

    #[test]
    fn seed_only_view_places_one_box_with_no_edges() {
        let view = ConeView {
            nodes: vec![endpoint(1)],
            ..ConeView::default()
        };
        let layout = layout_cone(&view);
        assert_eq!(layout.nodes.len(), 1);
        assert_eq!(layout.edges.len(), 0);
        assert!(!layout.nodes[0].frontier);
        assert_eq!(layout.nodes[0].x, CANVAS_PADDING);
        assert_eq!(layout.nodes[0].y, CANVAS_PADDING);
    }

    #[test]
    fn branching_children_share_a_column_in_distinct_rows() {
        let seed = endpoint(1);
        let child_a = net(2);
        let child_b = net(3);
        let view = ConeView {
            nodes: vec![seed.clone(), child_a.clone(), child_b.clone()],
            edges: vec![
                ConeEdge {
                    from: seed.clone(),
                    to: child_a.clone(),
                    relation: RelationKind::Wire,
                },
                ConeEdge {
                    from: seed.clone(),
                    to: child_b.clone(),
                    relation: RelationKind::Wire,
                },
            ],
            frontier: vec![ConeTarget::Net(NetId::from_raw(2)), ConeTarget::Net(NetId::from_raw(3))],
            ..ConeView::default()
        };
        let layout = layout_cone(&view);
        assert_eq!(layout.nodes.len(), 3);

        let seed_pos = layout.nodes.iter().find(|p| p.node == seed).unwrap();
        let a_pos = layout.nodes.iter().find(|p| p.node == child_a).unwrap();
        let b_pos = layout.nodes.iter().find(|p| p.node == child_b).unwrap();

        assert_eq!(seed_pos.x, CANVAS_PADDING);
        assert!(!seed_pos.frontier);
        assert_eq!(a_pos.x, b_pos.x, "both children are one BFS hop from the seed");
        assert_ne!(a_pos.y, b_pos.y, "children in the same column get distinct rows");
        assert!(a_pos.frontier && b_pos.frontier);

        assert_eq!(layout.edges.len(), 2);
        assert!(layout.edges.iter().all(|edge| edge.dashed), "unexpanded children stay dashed");
    }

    #[test]
    fn cycle_terminates_and_dedupes_the_reciprocal_edge() {
        let seed = endpoint(1);
        let a = net(2);
        let view = ConeView {
            nodes: vec![seed.clone(), a.clone()],
            edges: vec![
                ConeEdge {
                    from: seed.clone(),
                    to: a.clone(),
                    relation: RelationKind::Wire,
                },
                ConeEdge {
                    from: a.clone(),
                    to: seed.clone(),
                    relation: RelationKind::Wire,
                },
            ],
            frontier: vec![],
            ..ConeView::default()
        };
        let layout = layout_cone(&view);
        assert_eq!(layout.nodes.len(), 2);
        assert_eq!(layout.edges.len(), 1, "both directions of the same pair collapse to one line");
        assert!(!layout.edges[0].dashed, "neither endpoint is on the frontier");
    }

    #[test]
    fn relation_kind_index_is_exhaustive_and_distinct() {
        let kinds = [
            RelationKind::Wire,
            RelationKind::Label,
            RelationKind::Power,
            RelationKind::Hierarchy,
            RelationKind::Bus,
            RelationKind::Component,
        ];
        let indices: HashSet<usize> = kinds.iter().copied().map(relation_kind_index).collect();
        assert_eq!(indices.len(), kinds.len());
    }
}
