//! The song as a cycle: one node per part (a note is its own dashed node), one arrow for each way
//! from a part to the next, numbered in the order the song walks them. Going forward the arrows
//! run above the nodes, coming back below, and a part sung twice in a row has a loop.
//!
//! [`graph_of`] and [`click_target`] are pure and tested without a window. [`show`] paints the
//! drawing for a state and returns the node that was clicked.

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use patmos_core::{Song, Step};
use patmos_kit::ThemeExt;

use crate::operator;
use patmos_kit::{self, Metrics};

const GRAPH_NODE_W: f32 = 84.0;
const GRAPH_NODE_H: f32 = 34.0;
const GRAPH_GAP: f32 = 40.0;
const GRAPH_PAD: f32 = 8.0;
const GRAPH_LIFT: f32 = 16.0;
const GRAPH_LANE: f32 = 13.0;
const GRAPH_LOOP: f32 = 24.0;
const GRAPH_NUMBER_H: f32 = 12.0;
const GRAPH_ARROW: f32 = 6.0;
const GRAPH_EDGE_W: f32 = 1.5;
const GRAPH_EDGE_NOW_W: f32 = 2.5;
const GRAPH_EDGE_OUT_W: f32 = 2.0;
const GRAPH_EDGE_PLAN_W: f32 = 3.0;
const GRAPH_DASH: f32 = 5.0;
const GRAPH_DASH_GAP: f32 = 3.0;
const GRAPH_NODE_BORDER: f32 = 1.5;
const GRAPH_OPTION_BORDER: f32 = 2.5;
const GRAPH_LABEL_CHARS: usize = 12;

/// A part of the song. `section` is `None` for an instrumental step (and a step that names no
/// section), which is its own node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Node {
    pub label: String,
    pub note: bool,
    /// How many times the song comes to this node.
    pub visits: usize,
    /// The first step that is this node.
    pub first: usize,
    pub section: Option<usize>,
}

/// A way from one part to the next. `at` lists the numbers of the steps it is walked to: the
/// step just arrived at, counted from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Edge {
    pub from: usize,
    pub to: usize,
    pub at: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(crate) struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub node_of_step: Vec<usize>,
}

fn cut(text: &str) -> String {
    if text.chars().count() > GRAPH_LABEL_CHARS {
        let head: String = text.chars().take(GRAPH_LABEL_CHARS - 1).collect();
        format!("{head}…")
    } else {
        text.to_owned()
    }
}

/// What a node says: the section's name, else its label; a note says its first line.
fn node_label(song: &Song, section: usize) -> String {
    let Some(part) = song.sections.get(section) else {
        return "?".to_owned();
    };
    match part.note_text() {
        Some(text) => text.lines().next().unwrap_or_default().trim().to_owned(),
        None if part.name.is_empty() => part.label.clone(),
        None => part.name.clone(),
    }
}

/// The song as a cycle.
pub(crate) fn graph_of(song: &Song, arrangement: &[Step]) -> Graph {
    let mut nodes: Vec<Node> = Vec::new();
    let mut by_section: Vec<Option<usize>> = vec![None; song.sections.len()];
    let mut node_of_step = Vec::with_capacity(arrangement.len());
    for (at, step) in arrangement.iter().enumerate() {
        let known = match step {
            Step::Section(index) if *index < song.sections.len() => Some(*index),
            _ => None,
        };
        let node = match known {
            Some(index) => match by_section[index] {
                Some(node) => {
                    nodes[node].visits += 1;
                    node
                }
                None => {
                    nodes.push(Node {
                        label: node_label(song, index),
                        note: song.sections[index].is_note(),
                        visits: 1,
                        first: at,
                        section: Some(index),
                    });
                    by_section[index] = Some(nodes.len() - 1);
                    nodes.len() - 1
                }
            },
            None => {
                let label = match step {
                    Step::Instrumental => operator::INSTRUMENTAL_CHIP.to_owned(),
                    Step::Section(_) => "?".to_owned(),
                };
                nodes.push(Node {
                    label,
                    note: true,
                    visits: 1,
                    first: at,
                    section: None,
                });
                nodes.len() - 1
            }
        };
        node_of_step.push(node);
    }
    let mut edges: Vec<Edge> = Vec::new();
    for at in 1..node_of_step.len() {
        let (from, to) = (node_of_step[at - 1], node_of_step[at]);
        match edges.iter_mut().find(|e| e.from == from && e.to == to) {
            Some(edge) => edge.at.push(at),
            None => edges.push(Edge {
                from,
                to,
                at: vec![at],
            }),
        }
    }
    Graph {
        nodes,
        edges,
        node_of_step,
    }
}

/// The step a click on `node` goes to: the planned next step when it is that node, else the
/// node's next occurrence after `current`, else its first. With no current step (nothing is on
/// air) it is the first. `None` when the node has no step.
pub(crate) fn click_target(graph: &Graph, current: Option<usize>, node: usize) -> Option<usize> {
    let steps: Vec<usize> = graph
        .node_of_step
        .iter()
        .enumerate()
        .filter_map(|(step, of)| (*of == node).then_some(step))
        .collect();
    let Some(current) = current else {
        return steps.first().copied();
    };
    if steps.contains(&(current + 1)) {
        return Some(current + 1);
    }
    steps
        .iter()
        .copied()
        .find(|step| *step > current)
        .or_else(|| steps.first().copied())
}

/// What the graph is drawn for: where the song is.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Where {
    /// The step on air, when the open song is live and not on a detour.
    pub step: Option<usize>,
    /// The node on air, which may be a detour's.
    pub here: Option<usize>,
    pub detour: bool,
}

/// The node on air for a live step, or for a detour into `section`.
pub(crate) fn here(graph: &Graph, step: Option<usize>, detour_section: Option<usize>) -> Where {
    if let Some(section) = detour_section {
        return Where {
            step: None,
            here: graph.nodes.iter().position(|n| n.section == Some(section)),
            detour: true,
        };
    }
    Where {
        step,
        here: step.and_then(|s| graph.node_of_step.get(s).copied()),
        detour: false,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    Loop,
    Straight,
    /// Above the nodes.
    Forward,
    /// Below the nodes.
    Back,
}

fn way(edge: &Edge) -> Way {
    if edge.from == edge.to {
        Way::Loop
    } else if edge.to == edge.from + 1 {
        Way::Straight
    } else if edge.to > edge.from {
        Way::Forward
    } else {
        Way::Back
    }
}

/// Distinct spans of `which`, shortest first: lane 0 is the nearest to the nodes.
fn spans(graph: &Graph, which: Way) -> Vec<usize> {
    let mut spans: Vec<usize> = graph
        .edges
        .iter()
        .filter(|e| way(e) == which)
        .map(|e| e.from.abs_diff(e.to))
        .collect();
    spans.sort_unstable();
    spans.dedup();
    spans
}

/// Sizes of the drawing at one scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Layout {
    pub node_w: f32,
    pub node_h: f32,
    pub gap: f32,
    pub pad: f32,
    pub top: f32,
    pub bottom: f32,
    pub width: f32,
    pub height: f32,
}

impl Layout {
    fn x(&self, node: usize) -> f32 {
        self.pad + node as f32 * (self.node_w + self.gap)
    }
}

pub(crate) fn layout(graph: &Graph, metrics: Metrics) -> Layout {
    let (node_w, node_h) = (metrics.px(GRAPH_NODE_W), metrics.px(GRAPH_NODE_H));
    let (gap, pad) = (metrics.px(GRAPH_GAP), metrics.px(GRAPH_PAD));
    let lift = |lanes: usize| -> f32 {
        if lanes == 0 {
            0.0
        } else {
            metrics.px(GRAPH_LIFT) + (lanes - 1) as f32 * metrics.px(GRAPH_LANE)
        }
    };
    let numbers = metrics.px(GRAPH_NUMBER_H);
    let looped = graph.edges.iter().any(|e| way(e) == Way::Loop);
    let loop_h = if looped { metrics.px(GRAPH_LOOP) } else { 0.0 };
    let top = lift(spans(graph, Way::Forward).len()).max(loop_h) + numbers;
    let bottom = lift(spans(graph, Way::Back).len()) + numbers;
    let count = graph.nodes.len();
    let width = if count == 0 {
        0.0
    } else {
        pad * 2.0 + count as f32 * node_w + (count - 1) as f32 * gap
    };
    Layout {
        node_w,
        node_h,
        gap,
        pad,
        top,
        bottom,
        width,
        height: top + node_h + bottom,
    }
}

/// A click: the node and whether it was the second click of a double click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Click {
    pub node: usize,
    pub double: bool,
}

/// Points of the quadratic curve `a`, `control`, `b`.
fn curve(a: Pos2, control: Pos2, b: Pos2) -> Vec<Pos2> {
    const STEPS: usize = 24;
    (0..=STEPS)
        .map(|i| {
            let t = i as f32 / STEPS as f32;
            let u = 1.0 - t;
            Pos2::new(
                u * u * a.x + 2.0 * u * t * control.x + t * t * b.x,
                u * u * a.y + 2.0 * u * t * control.y + t * t * b.y,
            )
        })
        .collect()
}

struct Shaped {
    points: Vec<Pos2>,
    label_at: Pos2,
}

fn shape(edge: &Edge, graph: &Graph, lay: &Layout, metrics: Metrics) -> Shaped {
    let top = lay.top;
    let node_y = top;
    let bottom = node_y + lay.node_h;
    let mid_y = node_y + lay.node_h * 0.5;
    let lane_lift = |spans: &[usize]| -> f32 {
        let span = edge.from.abs_diff(edge.to);
        let lane = spans.partition_point(|other| *other < span);
        metrics.px(GRAPH_LIFT) + lane as f32 * metrics.px(GRAPH_LANE)
    };
    let number_gap = metrics.px(GRAPH_NUMBER_H) * 0.5;
    let (fx, tx) = (lay.x(edge.from), lay.x(edge.to));
    match way(edge) {
        Way::Loop => {
            let a = Pos2::new(fx + lay.node_w * 0.3, top);
            let b = Pos2::new(fx + lay.node_w * 0.7, top);
            let rise = metrics.px(GRAPH_LOOP);
            let control = Pos2::new(fx + lay.node_w * 0.5, top - 2.0 * rise);
            Shaped {
                points: curve(a, control, b),
                label_at: Pos2::new(fx + lay.node_w * 0.5, top - rise - number_gap),
            }
        }
        Way::Straight => Shaped {
            points: vec![Pos2::new(fx + lay.node_w, mid_y), Pos2::new(tx, mid_y)],
            label_at: Pos2::new(fx + lay.node_w + lay.gap * 0.5, mid_y - number_gap - 2.0),
        },
        Way::Forward => {
            let rise = lane_lift(&spans(graph, Way::Forward));
            let a = Pos2::new(fx + lay.node_w * 0.75, top);
            let b = Pos2::new(tx + lay.node_w * 0.25, top);
            let mid = (a.x + b.x) * 0.5;
            Shaped {
                points: curve(a, Pos2::new(mid, top - 2.0 * rise), b),
                label_at: Pos2::new(mid, top - rise - number_gap),
            }
        }
        Way::Back => {
            let drop = lane_lift(&spans(graph, Way::Back));
            let a = Pos2::new(fx + lay.node_w * 0.25, bottom);
            let b = Pos2::new(tx + lay.node_w * 0.75, bottom);
            let mid = (a.x + b.x) * 0.5;
            Shaped {
                points: curve(a, Pos2::new(mid, bottom + 2.0 * drop), b),
                label_at: Pos2::new(mid, bottom + drop + number_gap),
            }
        }
    }
}

fn numbers(at: &[usize]) -> String {
    at.iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

fn paint_edge(
    ui: &egui::Ui,
    shaped: &Shaped,
    color: Color32,
    width: f32,
    dashed: bool,
    text: &str,
    metrics: Metrics,
) {
    let painter = ui.painter();
    let stroke = Stroke::new(width, color);
    if dashed {
        painter.extend(Shape::dashed_line(
            &shaped.points,
            stroke,
            metrics.px(GRAPH_DASH),
            metrics.px(GRAPH_DASH_GAP),
        ));
    } else {
        painter.add(Shape::line(shaped.points.clone(), stroke));
    }
    let n = shaped.points.len();
    if n >= 2 {
        let tip = shaped.points[n - 1];
        let back = shaped.points[n - 2];
        let dir = (tip - back).normalized();
        if dir.is_finite() {
            let size = metrics.px(GRAPH_ARROW);
            let side = Vec2::new(-dir.y, dir.x) * size * 0.5;
            let base = tip - dir * size;
            painter.add(Shape::convex_polygon(
                vec![tip, base + side, base - side],
                color,
                Stroke::NONE,
            ));
        }
    }
    let rect = Rect::from_center_size(
        shaped.label_at,
        Vec2::new(metrics.px(GRAPH_GAP) * 1.5, metrics.px(GRAPH_NUMBER_H)),
    );
    patmos_kit::paint_text(
        ui,
        rect,
        text,
        patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size())),
        color,
        Align2::CENTER_CENTER,
    );
}

/// A rectangle outline made of dashes.
fn dashed_rect(ui: &egui::Ui, rect: Rect, stroke: Stroke, metrics: Metrics) {
    let points = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
        rect.left_top(),
    ];
    ui.painter().extend(Shape::dashed_line(
        &points,
        stroke,
        metrics.px(GRAPH_DASH),
        metrics.px(GRAPH_DASH_GAP),
    ));
}

/// Paints the graph in the width the caller has: centred when it fits, in a horizontal scroll
/// area when it is wider. Returns the node that was clicked.
pub(crate) fn show(
    ui: &mut egui::Ui,
    metrics: Metrics,
    graph: &Graph,
    at: Where,
    id: &str,
) -> Option<Click> {
    if graph.nodes.is_empty() {
        return None;
    }
    let lay = layout(graph, metrics);
    let available = ui.available_width();
    let mut clicked = None;
    egui::ScrollArea::horizontal()
        .id_salt(id)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            let width = lay.width.max(available);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(width, lay.height), Sense::hover());
            let shift = ((width - lay.width) * 0.5).max(0.0);
            let lay = Layout {
                pad: lay.pad + shift,
                ..lay
            };
            let planned = at.step.map(|s| s + 1);
            let planned_node = planned.and_then(|s| graph.node_of_step.get(s).copied());
            let outs: Vec<usize> = graph
                .edges
                .iter()
                .filter(|e| Some(e.from) == at.here)
                .map(|e| e.to)
                .collect();
            // The plain arrows first, so a highlighted one is never covered.
            let rank = |e: &Edge| {
                let now = at.step.is_some_and(|s| e.at.contains(&s));
                let plan = at.step.is_some_and(|s| e.at.contains(&(s + 1)));
                let out = Some(e.from) == at.here;
                (
                    u8::from(now) + u8::from(out) * 2 + u8::from(plan) * 3,
                    now,
                    out,
                    plan,
                )
            };
            let mut order: Vec<&Edge> = graph.edges.iter().collect();
            order.sort_by_key(|e| rank(e).0);
            for edge in order {
                let (_, now, out, plan) = rank(edge);
                let (color, width, dashed) = if plan {
                    (ui.theme().tones.positive.border(), GRAPH_EDGE_PLAN_W, false)
                } else if out {
                    (ui.theme().tones.positive.border(), GRAPH_EDGE_OUT_W, true)
                } else if now {
                    (ui.theme().tones.accent.border(), GRAPH_EDGE_NOW_W, false)
                } else {
                    (ui.theme().text.muted, GRAPH_EDGE_W, false)
                };
                let flat = shape(edge, graph, &lay, metrics);
                let shaped = Shaped {
                    points: flat
                        .points
                        .iter()
                        .map(|q| *q + rect.min.to_vec2())
                        .collect(),
                    label_at: flat.label_at + rect.min.to_vec2(),
                };
                paint_edge(
                    ui,
                    &shaped,
                    color,
                    metrics.px(width),
                    dashed,
                    &numbers(&edge.at),
                    metrics,
                );
            }
            for (index, node) in graph.nodes.iter().enumerate() {
                let r = Rect::from_min_size(
                    Pos2::new(rect.left() + lay.x(index), rect.top() + lay.top),
                    Vec2::new(lay.node_w, lay.node_h),
                );
                let on = at.here == Some(index);
                let plan = !on && planned_node == Some(index);
                let option = !on && !plan && outs.contains(&index);
                let (fill, border, text, border_w) = if on {
                    let border = if at.detour {
                        ui.theme().black_text
                    } else {
                        ui.theme().tones.accent.border()
                    };
                    (
                        ui.theme().tones.accent.fill,
                        border,
                        ui.theme().tones.accent.text,
                        GRAPH_NODE_BORDER,
                    )
                } else if plan {
                    (
                        ui.theme().tones.positive.fill,
                        ui.theme().tones.positive.border(),
                        ui.theme().tones.positive.text,
                        GRAPH_NODE_BORDER,
                    )
                } else if option {
                    (
                        ui.theme().surface.card,
                        ui.theme().tones.positive.border(),
                        ui.theme().text.primary,
                        GRAPH_OPTION_BORDER,
                    )
                } else {
                    (
                        ui.theme().surface.card,
                        ui.theme().border.control,
                        ui.theme().text.primary,
                        GRAPH_NODE_BORDER,
                    )
                };
                let response = ui
                    .interact(r, ui.scope_id().with((id, "node", index)), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                patmos_kit::name_button(&response, node.label.to_string());
                let fill = if response.hovered() {
                    patmos_kit::lighten(fill)
                } else {
                    fill
                };
                let radius = metrics.radius(patmos_kit::radius::MD);
                let stroke = Stroke::new(metrics.px(border_w), border);
                ui.painter().rect_filled(r, radius, fill);
                if node.note && !on && !plan && !option {
                    dashed_rect(ui, r, stroke, metrics);
                } else {
                    ui.painter()
                        .rect_stroke(r, radius, stroke, egui::StrokeKind::Inside);
                }
                let label = cut(&node.label);
                if node.visits > 1 {
                    let (upper, lower) = r.split_top_bottom_at_fraction(0.55);
                    patmos_kit::paint_text(
                        ui,
                        upper,
                        &label,
                        patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
                        text,
                        Align2::CENTER_CENTER,
                    );
                    patmos_kit::paint_text(
                        ui,
                        lower,
                        &format!("×{}", node.visits),
                        patmos_kit::semibold(metrics.px(patmos_kit::TextRole::Small.size())),
                        text,
                        Align2::CENTER_TOP,
                    );
                } else {
                    patmos_kit::paint_text(
                        ui,
                        r,
                        &label,
                        patmos_kit::regular(metrics.px(patmos_kit::TextRole::Body.size())),
                        text,
                        Align2::CENTER_CENTER,
                    );
                }
                if node.label.chars().count() > GRAPH_LABEL_CHARS {
                    let _ = patmos_kit::TooltipExt::tooltip(response.clone(), node.label.clone());
                }
                if response.double_clicked() {
                    clicked = Some(Click {
                        node: index,
                        double: true,
                    });
                } else if response.clicked() {
                    clicked = Some(Click {
                        node: index,
                        double: false,
                    });
                }
            }
        });
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;
    use patmos_core::{Position, Row, rows};

    /// The mock's Blessed Assurance: a note, three verses with the chorus after each, the
    /// chorus twice at the end, and a note.
    fn blessed() -> Song {
        let chorus = "This is my story, this is my song";
        let text = format!(
            "// Instrumental\n\n[Verse 1]\nBlessed assurance\n\n[Chorus]\n{chorus}\n\n\
             [Verse 2]\nPerfect submission\n\n[Chorus]\n\n[Verse 3]\nPerfect submission, all\n\n\
             [Chorus]\n\n[Chorus]\n\n// Instrumental"
        );
        Song::from_pasted("Blessed Assurance", &text)
    }

    fn walk(graph: &Graph) -> Vec<usize> {
        graph.node_of_step.clone()
    }

    #[test]
    fn blessed_assurance_matches_the_mock() {
        let song = blessed();
        let graph = graph_of(&song, &song.arrangement);
        // Nodes in order of first walk: note, V1, C, V2, V3, note.
        let labels: Vec<&str> = graph.nodes.iter().map(|n| n.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "Instrumental",
                "Verse 1",
                "Chorus",
                "Verse 2",
                "Verse 3",
                "Instrumental"
            ]
        );
        let notes: Vec<bool> = graph.nodes.iter().map(|n| n.note).collect();
        assert_eq!(notes, [true, false, false, false, false, true]);
        let visits: Vec<usize> = graph.nodes.iter().map(|n| n.visits).collect();
        assert_eq!(visits, [1, 1, 4, 1, 1, 1]);
        assert_eq!(walk(&graph), [0, 1, 2, 3, 2, 4, 2, 2, 5]);
        let edges: Vec<(usize, usize, Vec<usize>)> = graph
            .edges
            .iter()
            .map(|e| (e.from, e.to, e.at.clone()))
            .collect();
        assert_eq!(
            edges,
            vec![
                (0, 1, vec![1]),
                (1, 2, vec![2]),
                (2, 3, vec![3]),
                (3, 2, vec![4]),
                (2, 4, vec![5]),
                (4, 2, vec![6]),
                (2, 2, vec![7]),
                (2, 5, vec![8]),
            ]
        );
    }

    #[test]
    fn a_note_and_a_self_loop() {
        let song = Song::from_pasted("T", "[A]\none\n\n// all sing\n\n[B]\ntwo\n\n[B]\n\n[A]");
        let graph = graph_of(&song, &song.arrangement);
        assert_eq!(walk(&graph), [0, 1, 2, 2, 0]);
        assert!(graph.nodes[1].note);
        assert_eq!(graph.nodes[1].label, "all sing");
        assert_eq!(graph.nodes[2].visits, 2);
        let looped = graph.edges.iter().find(|e| e.from == 2 && e.to == 2);
        assert_eq!(looped.map(|e| e.at.clone()), Some(vec![3]));
        let back = graph.edges.iter().find(|e| e.from == 2 && e.to == 0);
        assert_eq!(back.map(|e| e.at.clone()), Some(vec![4]));
    }

    #[test]
    fn an_instrumental_step_is_its_own_node() {
        let song = Song::from_pasted("T", "[A]\none");
        let arrangement = [Step::Section(0), Step::Instrumental, Step::Instrumental];
        let graph = graph_of(&song, &arrangement);
        assert_eq!(graph.nodes.len(), 3);
        assert!(graph.nodes[1].note && graph.nodes[1].section.is_none());
        assert_eq!(graph.nodes[1].label, operator::INSTRUMENTAL_CHIP);
    }

    #[test]
    fn a_click_goes_to_the_planned_next_else_the_next_occurrence() {
        let song = blessed();
        let graph = graph_of(&song, &song.arrangement);
        let chorus = 2;
        // On Verse 1 (step 1) the chorus is the planned next.
        assert_eq!(click_target(&graph, Some(1), chorus), Some(2));
        // On Verse 2 (step 3) the chorus is next (step 4), not a later one.
        assert_eq!(click_target(&graph, Some(3), chorus), Some(4));
        // On the chorus at step 6, the chorus again (the loop) is the planned next.
        assert_eq!(click_target(&graph, Some(6), chorus), Some(7));
        // Verse 3 is not next from step 2: it is its next occurrence.
        assert_eq!(click_target(&graph, Some(2), 4), Some(5));
        // Nothing later: it wraps to the first.
        assert_eq!(click_target(&graph, Some(7), 1), Some(1));
        // Nothing on air: the first.
        assert_eq!(click_target(&graph, None, chorus), Some(2));
    }

    #[test]
    fn a_node_click_agrees_with_the_session_rule() {
        use crate::session::{NodeTarget, node_target};
        let song = blessed();
        let graph = graph_of(&song, &song.arrangement);
        let played: Vec<Row> = rows(&song, &song.arrangement, 4);
        for (index, row) in played.iter().enumerate() {
            for (node, part) in graph.nodes.iter().enumerate() {
                let Some(section) = part.section else {
                    continue;
                };
                let Some(want) = click_target(&graph, Some(row.step), node) else {
                    continue;
                };
                match node_target(&played, Some(index), section) {
                    NodeTarget::Row(found) => {
                        assert_eq!(played[found].step, want, "row {index}, node {node}");
                    }
                    // Nothing later: a detour while live, where the graph would wrap.
                    NodeTarget::Detour(found) => {
                        assert_eq!(found, section);
                        assert!(want <= row.step, "row {index}, node {node}");
                    }
                    NodeTarget::Missing => panic!("every section has a row"),
                }
            }
        }
        // Nothing on air: the first row of the part.
        let first = node_target(&played, None, 2);
        assert!(matches!(first, NodeTarget::Row(r) if played[r].step == 2));
    }

    #[test]
    fn where_it_is() {
        let song = blessed();
        let graph = graph_of(&song, &song.arrangement);
        let at = here(&graph, Some(4), None);
        assert_eq!(at.here, Some(2));
        assert_eq!(at.step, Some(4));
        assert!(!at.detour);
        let detour = here(&graph, None, Some(3));
        assert_eq!(detour.here, Some(3));
        assert!(detour.detour && detour.step.is_none());
        assert_eq!(here(&graph, None, None).here, None);
        let _ = Position::Row(0);
    }

    #[test]
    fn it_fits_its_rectangle_at_1280_by_680() {
        // The graph rectangle is 507 x 190 at 1280 x 680 (the shell test), under a 36 high title.
        let (width, body) = (
            507.0 - 2.0 * patmos_kit::space::MD,
            190.0 - patmos_kit::TITLE_H - patmos_kit::space::MD * 0.5,
        );
        let song = blessed();
        let graph = graph_of(&song, &song.arrangement);
        for scale in [0.75, 1.0] {
            let lay = layout(&graph, Metrics::new(scale));
            assert!(lay.height <= body, "{scale}: {}", lay.height);
            assert!(lay.height > lay.node_h);
            // Six nodes in a row are wider than the rectangle: it scrolls sideways.
            assert!(lay.width > width * scale);
        }
        let short = Song::from_pasted("T", "[A]\none\n\n[B]\ntwo");
        let two = graph_of(&short, &short.arrangement);
        assert!(layout(&two, Metrics::new(1.0)).width < width);
    }

    #[test]
    fn it_paints_and_a_click_is_reported() {
        let song = blessed();
        let graph = graph_of(&song, &song.arrangement);
        let at = here(&graph, Some(3), None);
        let ctx = egui::Context::default();
        crate::operator::apply_style(&ctx);
        let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(507.0, 190.0));
        let lay = layout(&graph, Metrics::new(1.0));
        // Node 1 (Verse 1) sits at its column, under the top room.
        let target = Pos2::new(lay.x(1) + lay.node_w * 0.5, lay.top + lay.node_h * 0.5);
        let mut got = None;
        for events in [
            vec![egui::Event::PointerMoved(target)],
            vec![egui::Event::PointerButton {
                pos: target,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            vec![egui::Event::PointerButton {
                pos: target,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        ] {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(window),
                    events,
                    ..Default::default()
                },
                |ui| {
                    if let Some(click) = show(ui, Metrics::new(1.0), &graph, at, "g") {
                        got = Some(click);
                    }
                },
            )
            .drop_without_applying_deltas();
        }
        assert_eq!(
            got,
            Some(Click {
                node: 1,
                double: false
            })
        );
    }
}
