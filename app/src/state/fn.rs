use super::*;

/// Converts a [`SwarmSession`] roster into four reactive `EuvKanbanColumn` lanes (`Working`, `Waiting`, `Stopped`, `Killed`).
///
/// # Arguments
///
/// - `&SwarmSession` - Active Antigravity Swarm session snapshot.
///
/// # Returns
///
/// - `Vec<EuvKanbanColumn>` - Ordered Kanban lanes populated with worker cards.
#[must_use]
pub fn build_swarm_kanban_columns(session: &SwarmSession) -> Vec<EuvKanbanColumn> {
    let lane_defs: [(SwarmMemberState, &str, EuvKanbanPriority); 4] = [
        (
            SwarmMemberState::Working,
            SWARM_STATE_WORKING,
            EuvKanbanPriority::High,
        ),
        (
            SwarmMemberState::Waiting,
            SWARM_STATE_WAITING,
            EuvKanbanPriority::Medium,
        ),
        (
            SwarmMemberState::Stopped,
            SWARM_STATE_STOPPED,
            EuvKanbanPriority::Low,
        ),
        (
            SwarmMemberState::Killed,
            SWARM_STATE_KILLED,
            EuvKanbanPriority::Low,
        ),
    ];
    let mut columns: Vec<EuvKanbanColumn> = Vec::with_capacity(lane_defs.len());
    for (target_state, title, priority) in lane_defs.into_iter() {
        let mut cards: Vec<EuvKanbanCard> = Vec::new();
        for member in session.get_members().iter() {
            if member.get_state() != target_state {
                continue;
            }
            let mut card: EuvKanbanCard =
                EuvKanbanCard::new(member.get_name().clone(), member.get_name().clone());
            card.set_description(member.get_brief().clone());
            card.set_priority(priority);
            card.set_assignee(member.get_owner().clone());
            card.set_tags(vec![
                member.get_workspace_mode().as_str().to_string(),
                member.get_model().clone(),
            ]);
            cards.push(card);
        }
        let mut col: EuvKanbanColumn =
            EuvKanbanColumn::new(title.to_ascii_lowercase(), title.to_string());
        col.set_cards(cards);
        columns.push(col);
    }
    columns
}

/// Converts a protocol [`FileTreeNode`] recursively into an `euv_ui::EuvTreeNode` hierarchy displaying clean basenames.
///
/// # Arguments
///
/// - `&FileTreeNode` - Workspace filesystem tree node.
///
/// # Returns
///
/// - `EuvTreeNode` - Native `EuvTree` display node with clean filename labels.
#[must_use]
pub fn convert_file_tree_to_euv_node(node: &FileTreeNode) -> EuvTreeNode {
    let label: String = node.get_name().clone();
    let children: Vec<EuvTreeNode> = node
        .get_children()
        .iter()
        .map(convert_file_tree_to_euv_node)
        .collect();
    EuvTreeNode::new(label, children)
}

/// Computes the initial expanded directory set opening top-level workspace folders cleanly without overwhelming deep nesting.
///
/// # Arguments
///
/// - `&FileTreeNode` - Workspace root directory tree.
///
/// # Returns
///
/// - `BTreeSet<String>` - Initial set of expanded relative directory paths.
#[must_use]
pub fn collect_default_expanded_dirs(root: &FileTreeNode) -> BTreeSet<String> {
    let mut expanded: BTreeSet<String> = BTreeSet::new();
    let _: bool = expanded.insert(String::new());
    for child in root.get_children().iter() {
        if child.get_is_dir()
            && !child.get_rel_path().is_empty()
            && !child.get_children().is_empty()
        {
            let _: bool = expanded.insert(child.get_rel_path().clone());
        }
    }
    expanded
}

/// Recursively flattens visible nested tree rows respecting `expanded` directory states.
///
/// # Arguments
///
/// - `&[FileTreeNode]` - Sibling filesystem nodes at `depth`.
/// - `usize` - Current zero-based visual depth.
/// - `&BTreeSet<String>` - Expanded relative directory paths.
/// - `&mut Vec<CodeTreeVisibleRow>` - Output row accumulator.
fn collect_nested_tree_rows(
    nodes: &[FileTreeNode],
    depth: usize,
    expanded: &BTreeSet<String>,
    out: &mut Vec<CodeTreeVisibleRow>,
) {
    for node in nodes.iter() {
        let rel: &str = node.get_rel_path().as_str();
        let is_dir: bool = node.get_is_dir();
        let is_open: bool = is_dir && expanded.contains(rel);
        out.push(CodeTreeVisibleRow::new(
            rel.to_string(),
            node.get_name().clone(),
            String::new(),
            depth,
            is_dir,
            is_open,
            node.get_size_bytes(),
        ));
        if is_open {
            collect_nested_tree_rows(node.get_children(), depth + 1, expanded, out);
        }
    }
}

/// Recursively collects flat filtered file matches whose relative path contains `needle_lower`.
///
/// # Arguments
///
/// - `&[FileTreeNode]` - Sibling filesystem nodes to search.
/// - `&str` - Lowercased filter substring.
/// - `&mut Vec<CodeTreeVisibleRow>` - Output matching file rows.
fn collect_filtered_file_rows(
    nodes: &[FileTreeNode],
    needle_lower: &str,
    out: &mut Vec<CodeTreeVisibleRow>,
) {
    for node in nodes.iter() {
        if node.get_is_dir() {
            collect_filtered_file_rows(node.get_children(), needle_lower, out);
        } else {
            let rel: &str = node.get_rel_path().as_str();
            if rel.to_ascii_lowercase().contains(needle_lower)
                || node.get_name().to_ascii_lowercase().contains(needle_lower)
            {
                let parent_dir: String = Path::new(rel)
                    .parent()
                    .and_then(|p: &Path| p.to_str())
                    .unwrap_or("")
                    .to_string();
                out.push(CodeTreeVisibleRow::new(
                    rel.to_string(),
                    node.get_name().clone(),
                    parent_dir,
                    0,
                    false,
                    false,
                    node.get_size_bytes(),
                ));
            }
        }
    }
}

/// Flattens `root` into visible Codex Code Explorer rows showing clean basenames (or flat filtered search results when `filter_query` is non-empty).
///
/// # Arguments
///
/// - `&FileTreeNode` - Workspace root directory tree.
/// - `&BTreeSet<String>` - Currently expanded directory paths.
/// - `&str` - Active instant filter query string.
///
/// # Returns
///
/// - `Vec<CodeTreeVisibleRow>` - Ordered rows ready for rendering in the right Files pane.
#[must_use]
pub fn flatten_visible_tree_rows(
    root: &FileTreeNode,
    expanded: &BTreeSet<String>,
    filter_query: &str,
) -> Vec<CodeTreeVisibleRow> {
    let trimmed: &str = filter_query.trim();
    let mut out: Vec<CodeTreeVisibleRow> = Vec::new();
    if trimmed.is_empty() {
        collect_nested_tree_rows(root.get_children(), 0, expanded, &mut out);
    } else {
        let needle: String = trimmed.to_ascii_lowercase();
        collect_filtered_file_rows(root.get_children(), &needle, &mut out);
    }
    out
}
