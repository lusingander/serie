use std::{cmp::Reverse, collections::BTreeMap};

use rustc_hash::{FxHashMap, FxHashSet};

use crate::git::{Commit, CommitHash, Ref, Repository};

type CommitPosMap<'a> = FxHashMap<&'a CommitHash, (usize, usize)>;

#[derive(Debug)]
pub struct Graph<'a> {
    pub commits: Vec<&'a Commit>,
    pub commit_pos_map: CommitPosMap<'a>,
    pub edges: Vec<Vec<Edge>>,
    pub max_pos_x: usize,
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Edge {
    pub edge_type: EdgeType,
    pub pos_x: usize,
    pub associated_line_pos_x: usize,
}

impl Edge {
    pub fn new(edge_type: EdgeType, pos_x: usize, line_pos_x: usize) -> Self {
        Self {
            edge_type,
            pos_x,
            associated_line_pos_x: line_pos_x,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EdgeType {
    Vertical,    // │
    Horizontal,  // ─
    Up,          // ╵
    Down,        // ╷
    Left,        // ╴
    Right,       // ╶
    RightTop,    // ╮
    RightBottom, // ╯
    LeftTop,     // ╭
    LeftBottom,  // ╰
}

impl EdgeType {
    pub fn is_vertically_related(&self) -> bool {
        matches!(self, EdgeType::Vertical | EdgeType::Up | EdgeType::Down)
    }
}

pub fn calc_graph<'a>(repository: &'a Repository, primary_branch: Option<&str>) -> Graph<'a> {
    let commits = repository.all_commits();

    let (commit_pos_map, warning) = calc_commit_positions(&commits, repository, primary_branch);
    let (graph_edges, max_pos_x) = calc_edges(&commit_pos_map, &commits, repository);

    Graph {
        commits,
        commit_pos_map,
        edges: graph_edges,
        max_pos_x,
        warning,
    }
}

fn find_primary_branch_tip<'a>(
    repository: &'a Repository,
    primary_branch: &str,
) -> Option<&'a CommitHash> {
    if primary_branch.is_empty() {
        return None;
    }

    for r in repository.all_refs() {
        if let Ref::Branch { name, target } = r {
            if name == primary_branch {
                return Some(target);
            }
        }
    }

    None
}

fn primary_branch_spine<'a>(
    commits: &[&'a Commit],
    repository: &'a Repository,
    primary_branch: Option<&str>,
) -> (FxHashSet<&'a CommitHash>, Option<String>) {
    let Some(branch) = primary_branch else {
        return (FxHashSet::default(), None);
    };

    let Some(tip) = find_primary_branch_tip(repository, branch) else {
        let msg = format!("Primary branch '{branch}' could not be resolved");
        return (FxHashSet::default(), Some(msg));
    };

    if !commits.iter().any(|c| &c.commit_hash == tip) {
        let msg = format!("Primary branch '{branch}' tip is not included in the loaded commits");
        return (FxHashSet::default(), Some(msg));
    }

    let mut spine = FxHashSet::default();
    let mut current = Some(tip);

    while let Some(hash) = current {
        spine.insert(hash);
        current = repository
            .commit(hash)
            .and_then(|commit| commit.parent_commit_hashes.first());
    }

    (spine, None)
}

fn calc_commit_positions<'a>(
    commits: &[&'a Commit],
    repository: &'a Repository,
    primary_branch: Option<&str>,
) -> (CommitPosMap<'a>, Option<String>) {
    let mut commit_pos_map: CommitPosMap = FxHashMap::default();
    let (primary_spine, warning) = primary_branch_spine(commits, repository, primary_branch);
    let min_col = usize::from(!primary_spine.is_empty());
    let mut commit_line_state: Vec<Option<&CommitHash>> = vec![None; min_col];
    let mut detour_columns: FxHashMap<usize, &Commit> = FxHashMap::default();

    let is_first_parent_of = |parent: &CommitHash, child: &CommitHash| {
        repository
            .commit(child)
            .and_then(|child| child.parent_commit_hashes.first())
            == Some(parent)
    };

    let has_merged_tip = |merge: &Commit| {
        let Some(tip) = merge.parent_commit_hashes.get(1) else {
            return false;
        };
        repository.commit(tip).is_some()
            && !primary_spine.contains(tip)
            && matches!(repository.children_hash(tip), [child] if child == &merge.commit_hash)
    };

    for (pos_y, commit) in commits.iter().enumerate() {
        let hash = &commit.commit_hash;
        let children = repository.children_hash(hash);

        // Release all first-parent lines, inheriting the leftmost column.
        let inherited_x = children
            .iter()
            .filter_map(|child| {
                let (x, y) = commit_pos_map[child];
                if commits[y].parent_commit_hashes[0] != *hash {
                    return None;
                }
                commit_line_state[x] = None;
                Some(x)
            })
            .min();

        let pos_x = if primary_spine.contains(hash) {
            0
        } else if let Some(x) = inherited_x {
            x
        } else if children.is_empty() {
            first_vacant_line(&commit_line_state, min_col).unwrap_or(commit_line_state.len())
        } else {
            // A merged tip can only reuse a column that was free at its first merge.
            commit_line_state
                .iter()
                .position(|&line| line == Some(hash))
                .unwrap_or(commit_line_state.len())
        };
        add_commit_line(commit, &mut commit_line_state, pos_x);

        // Stop protecting a detour once it reaches its parent or a tip takes its column.
        detour_columns
            .retain(|&x, parent| &parent.commit_hash != hash && commit_line_state[x].is_none());

        // Reserve a vacant column where a merged branch first appears on screen.
        // Allocate new columns only at the tip to preserve the order of parallel branches.
        for parent in commit.parent_commit_hashes.iter().skip(1) {
            let Some(parent_commit) = repository.commit(parent) else {
                continue;
            };
            let children = repository.children_hash(parent);
            if children
                .iter()
                .any(|child| commit_pos_map.contains_key(child))
            {
                continue;
            }
            let mut vacant =
                (min_col..commit_line_state.len()).filter(|&x| commit_line_state[x].is_none());
            let mut clear = vacant.clone().filter(|x| !detour_columns.contains_key(x));
            if children
                .iter()
                .any(|child| is_first_parent_of(parent, child))
            {
                // A first-parent child between this merge and its parent can
                // force a detour. Keep the rightmost vacancy clear so other
                // branches can still take the leftmost columns.
                if let Some(x) = clear.next_back() {
                    detour_columns.insert(x, parent_commit);
                }
            } else if !primary_spine.contains(parent) {
                // A sync that ends at another merge can hand its column to
                // that merge's tip. Keep it clear across intervening merges.
                let can_reuse =
                    |x: &usize| !detour_columns.get(x).copied().is_some_and(has_merged_tip);
                if let Some(x) = clear.next().or_else(|| vacant.find(can_reuse)) {
                    commit_line_state[x] = Some(parent);
                }
            }
        }

        commit_pos_map.insert(hash, (pos_x, pos_y));
    }

    (commit_pos_map, warning)
}

fn first_vacant_line(commit_line_state: &[Option<&CommitHash>], min_col: usize) -> Option<usize> {
    commit_line_state
        .iter()
        .enumerate()
        .skip(min_col)
        .find_map(|(x, line)| line.is_none().then_some(x))
}

fn add_commit_line<'a>(
    commit: &'a Commit,
    commit_line_state: &mut Vec<Option<&'a CommitHash>>,
    pos_x: usize,
) {
    if commit_line_state.len() <= pos_x {
        commit_line_state.resize(pos_x + 1, None);
    }
    commit_line_state[pos_x] = Some(&commit.commit_hash);
}

#[derive(Debug, Clone)]
struct WrappedEdge<'a> {
    edge: Edge,
    edge_parent_hash: &'a CommitHash,
}

impl<'a> WrappedEdge<'a> {
    fn new(
        edge_type: EdgeType,
        pos_x: usize,
        line_pos_x: usize,
        edge_parent_hash: &'a CommitHash,
    ) -> Self {
        Self {
            edge: Edge::new(edge_type, pos_x, line_pos_x),
            edge_parent_hash,
        }
    }
}

struct MergeDetour {
    parent: (usize, usize),
    // Filtering the repository's children preserves display order, topmost first.
    children: Vec<(usize, usize)>,
}

impl MergeDetour {
    // A column that works for the longest connection also works for all shorter ones.
    fn top_child(&self) -> (usize, usize) {
        self.children[0]
    }
}

fn calc_edges(
    commit_pos_map: &CommitPosMap,
    commits: &[&Commit],
    repository: &Repository,
) -> (Vec<Vec<Edge>>, usize) {
    let mut edges: Vec<Vec<WrappedEdge>> = vec![vec![]; commits.len()];
    let mut last_commit_y = Vec::new();
    let mut detours = Vec::new();

    // Draw first-parent lines and direct merges before routing any detours.
    for commit in commits {
        let hash = &commit.commit_hash;
        let parent = commit_pos_map[hash];
        let (pos_x, pos_y) = parent;
        if pos_x >= last_commit_y.len() {
            last_commit_y.resize(pos_x + 1, None);
        }

        let mut blocked_children = Vec::new();
        for child_hash in repository.children_hash(hash) {
            let child = commit_pos_map[child_hash];
            let line_x = if commits[child.1].parent_commit_hashes[0] == *hash {
                child.0
            } else if last_commit_y[pos_x].is_some_and(|y| y > child.1) {
                // A reused column is either inherited from a first-parent child
                // or reserved at the first merge. Only an intervening commit in
                // that column can block a direct merge.
                blocked_children.push(child);
                continue;
            } else {
                pos_x
            };
            draw_connections(&mut edges, parent, &[child], line_x, line_x, hash);
        }
        last_commit_y[pos_x] = Some(pos_y);
        if !blocked_children.is_empty() {
            detours.push(MergeDetour {
                parent,
                children: blocked_children,
            });
        }

        // Extend the line below the last row when max_count excludes the first parent.
        if !commit.parent_commit_hashes.is_empty()
            && repository.commit(&commit.parent_commit_hashes[0]).is_none()
        {
            edges[pos_y].push(WrappedEdge::new(EdgeType::Down, pos_x, pos_x, hash));
            ((pos_y + 1)..commits.len()).for_each(|y| {
                edges[y].push(WrappedEdge::new(EdgeType::Vertical, pos_x, pos_x, hash));
            });
        }
    }

    let commit_width = last_commit_y.len();
    let mut max_pos_x = commit_width.saturating_sub(1);
    let mut remaining = detours.as_slice();
    while let Some(last) = remaining.last() {
        // Detours are in parent row order. Walk up to find the whole group of
        // overlapping spans so a change in routing stays local to that group.
        let mut start = remaining.len() - 1;
        let mut top = last.top_child().1;
        while start > 0 && remaining[start - 1].parent.1 > top {
            start -= 1;
            top = top.min(remaining[start].top_child().1);
        }
        let (rest, group) = remaining.split_at(start);
        remaining = rest;

        let columns = detour_columns(group, commit_width, commit_pos_map, commits, &edges);
        for (detour, line_x) in group.iter().zip(columns) {
            let (parent_x, parent_y) = detour.parent;
            draw_connections(
                &mut edges,
                detour.parent,
                &detour.children,
                line_x,
                parent_x,
                &commits[parent_y].commit_hash,
            );
            max_pos_x = max_pos_x.max(line_x);
        }
    }

    let edges: Vec<Vec<Edge>> = edges
        .into_iter()
        .map(|es| {
            let mut es: Vec<Edge> = es.into_iter().map(|e| e.edge).collect();
            es.sort_by_key(|e| (e.associated_line_pos_x, e.pos_x, e.edge_type));
            es.dedup();
            es
        })
        .collect();

    (edges, max_pos_x)
}

fn detour_columns(
    group: &[MergeDetour],
    commit_width: usize,
    commit_pos_map: &CommitPosMap,
    commits: &[&Commit],
    edges: &[Vec<WrappedEdge>],
) -> Vec<usize> {
    // Commit positions and direct edges are the same for every routing order.
    let mut blocked = Vec::with_capacity(group.len());
    for detour in group {
        let mut occupied = vec![false; commit_width];
        for x in occupied_columns(
            commit_pos_map,
            commits,
            edges,
            detour.parent.1,
            detour.top_child().1,
        ) {
            occupied[x] = true;
        }
        blocked.push(occupied);
    }

    let assign = |order: &[usize]| {
        let mut spans = vec![BTreeMap::new(); commit_width];
        let mut columns = vec![0; group.len()];
        for &i in order {
            let (parent_x, parent_y) = group[i].parent;
            let (child_x, child_y) = group[i].top_child();

            // Spans in a column are disjoint. Check the last one starting before
            // this parent, even when detours are assigned out of row order.
            let line_x = (0..spans.len())
                .filter(|&x| x >= commit_width || !blocked[i][x])
                .filter(|&x| {
                    spans[x]
                        .range(..parent_y)
                        .next_back()
                        .is_none_or(|(_, &end)| end <= child_y)
                })
                .min_by_key(|&x| (x.abs_diff(parent_x) + x.abs_diff(child_x), x))
                .unwrap_or(spans.len());
            if line_x == spans.len() {
                spans.push(BTreeMap::new());
            }
            spans[line_x].insert(child_y, parent_y);
            columns[i] = line_x;
        }
        // Unrelated branches can make the graph wider than this group.
        // Compare only the rightmost column the detours actually use.
        let rightmost = columns.iter().copied().max().unwrap();
        (rightmost, columns)
    };

    let mut order: Vec<_> = (0..group.len()).collect();
    let mut best = assign(&order);
    if group.len() > 1 {
        order.reverse();
        let reverse = assign(&order);
        if reverse.0 < best.0 {
            best = reverse;
        }
    }

    // Both parent orders can split a column needed by a longer connection.
    // Give the longest spans first choice, keeping the earlier plans on ties.
    if group.len() > 2 {
        order.sort_unstable_by_key(|&i| {
            let detour = &group[i];
            (Reverse(detour.parent.1 - detour.top_child().1), i)
        });
        let longest_first = assign(&order);
        if longest_first.0 < best.0 {
            best = longest_first;
        }
    }
    best.1
}

fn occupied_columns<'a>(
    commit_pos_map: &'a CommitPosMap<'a>,
    commits: &'a [&'a Commit],
    edges: &'a [Vec<WrappedEdge<'a>>],
    parent_y: usize,
    child_y: usize,
) -> impl Iterator<Item = usize> + 'a {
    let parent_hash = &commits[parent_y].commit_hash;
    let commit_columns = commits[(child_y + 1)..parent_y]
        .iter()
        .map(|commit| commit_pos_map[&commit.commit_hash].0);
    let edge_columns = (child_y..=parent_y).flat_map(move |y| {
        edges[y].iter().filter_map(move |edge| {
            // At the endpoints, only vertical segments facing the interval overlap.
            let overlaps = match edge.edge.edge_type {
                EdgeType::Vertical => true,
                EdgeType::Up | EdgeType::LeftBottom | EdgeType::RightBottom => y > child_y,
                EdgeType::Down | EdgeType::LeftTop | EdgeType::RightTop => y < parent_y,
                _ => false,
            };
            (overlaps && edge.edge_parent_hash != parent_hash).then_some(edge.edge.pos_x)
        })
    });
    commit_columns.chain(edge_columns)
}

fn draw_connections<'a>(
    edges: &mut [Vec<WrappedEdge<'a>>],
    parent: (usize, usize),
    children: &[(usize, usize)],
    line_x: usize,
    color_x: usize,
    parent_hash: &'a CommitHash,
) {
    let mut draw_endpoint = |(x, y): (usize, usize), straight, left_corner, right_corner| {
        if line_x == x {
            edges[y].push(WrappedEdge::new(straight, x, color_x, parent_hash));
            return;
        }
        let (side, corner) = if line_x < x {
            (EdgeType::Left, left_corner)
        } else {
            (EdgeType::Right, right_corner)
        };
        edges[y].push(WrappedEdge::new(side, x, color_x, parent_hash));
        for x in (x.min(line_x) + 1)..x.max(line_x) {
            edges[y].push(WrappedEdge::new(
                EdgeType::Horizontal,
                x,
                color_x,
                parent_hash,
            ));
        }
        edges[y].push(WrappedEdge::new(corner, line_x, color_x, parent_hash));
    };

    draw_endpoint(
        parent,
        EdgeType::Up,
        EdgeType::LeftBottom,
        EdgeType::RightBottom,
    );
    for &child in children {
        draw_endpoint(child, EdgeType::Down, EdgeType::LeftTop, EdgeType::RightTop);
    }

    // All children join the same vertical line from the topmost child to the parent.
    let top_y = children[0].1;
    for row_edges in &mut edges[(top_y + 1)..parent.1] {
        row_edges.push(WrappedEdge::new(
            EdgeType::Vertical,
            line_x,
            color_x,
            parent_hash,
        ));
    }
}
