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

/// Converts a protocol [`FileTreeNode`] recursively into an `euv_ui::EuvTreeNode` hierarchy.
///
/// # Arguments
///
/// - `&FileTreeNode` - Workspace filesystem tree node.
///
/// # Returns
///
/// - `EuvTreeNode` - Native `EuvTree` display node preserving relative path selection labels.
#[must_use]
pub fn convert_file_tree_to_euv_node(node: &FileTreeNode) -> EuvTreeNode {
    let label: String = if node.get_rel_path().is_empty() {
        node.get_name().clone()
    } else {
        node.get_rel_path().clone()
    };
    let children: Vec<EuvTreeNode> = node
        .get_children()
        .iter()
        .map(convert_file_tree_to_euv_node)
        .collect();
    EuvTreeNode::new(label, children)
}
