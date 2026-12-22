use super::*;

fn make_desc(
    index: usize,
    call_id: &str,
    tool_name: &str,
    mode: ToolConcurrencyMode,
    mcp_server: Option<&str>,
    resources: Vec<ToolResourceAccess>,
    explicit_depends_on: Vec<String>,
) -> ToolCallDescriptor {
    let mut desc: ToolCallDescriptor = ToolCallDescriptor::new(
        index,
        call_id.to_string(),
        tool_name.to_string(),
        mode,
        true,
    );
    let _: &mut ToolCallDescriptor = desc
        .set_mcp_server(mcp_server.map(str::to_string))
        .set_resources(resources)
        .set_explicit_depends_on(explicit_depends_on);
    desc
}

#[test]
fn tool_plan_parallel_serial_hybrid_hazards_and_cycles() {
    let batch: Vec<ToolCallDescriptor> = vec![
        make_desc(
            0,
            "c0",
            "read_file",
            ToolConcurrencyMode::ParallelRead,
            None,
            vec![ToolResourceAccess::new(
                ToolResourceKey::FilePath("src/a.rs".to_string()),
                ResourceAccessKind::SharedRead,
            )],
            Vec::new(),
        ),
        make_desc(
            1,
            "c1",
            "read_file",
            ToolConcurrencyMode::ParallelRead,
            None,
            vec![ToolResourceAccess::new(
                ToolResourceKey::FilePath("src/a.rs".to_string()),
                ResourceAccessKind::SharedRead,
            )],
            Vec::new(),
        ),
        make_desc(
            2,
            "c2",
            "edit_file",
            ToolConcurrencyMode::ResourceWrite,
            None,
            vec![ToolResourceAccess::new(
                ToolResourceKey::FilePath("src/a.rs".to_string()),
                ResourceAccessKind::ExclusiveWrite,
            )],
            Vec::new(),
        ),
        make_desc(
            3,
            "c3",
            "edit_file",
            ToolConcurrencyMode::ResourceWrite,
            None,
            vec![ToolResourceAccess::new(
                ToolResourceKey::FilePath("src/b.rs".to_string()),
                ResourceAccessKind::ExclusiveWrite,
            )],
            Vec::new(),
        ),
        make_desc(
            4,
            "c4",
            "run_command",
            ToolConcurrencyMode::ExclusiveBarrier,
            None,
            vec![ToolResourceAccess::new(
                ToolResourceKey::GlobalBarrier,
                ResourceAccessKind::ExclusiveWrite,
            )],
            Vec::new(),
        ),
        make_desc(
            5,
            "c5",
            "list_directory",
            ToolConcurrencyMode::ParallelRead,
            None,
            vec![ToolResourceAccess::new(
                ToolResourceKey::DirectoryPath("src".to_string()),
                ResourceAccessKind::SharedRead,
            )],
            Vec::new(),
        ),
        make_desc(
            6,
            "c6",
            "mcp__github__get_issue",
            ToolConcurrencyMode::ParallelRead,
            Some("github"),
            vec![ToolResourceAccess::new(
                ToolResourceKey::McpServer("github".to_string()),
                ResourceAccessKind::SharedRead,
            )],
            Vec::new(),
        ),
    ];
    let plan: ToolExecutionPlan =
        ToolExecutionPlan::compile(batch, ToolScheduleConfig::default()).unwrap();
    assert_eq!(plan.get_waves().len(), 4);
    assert_eq!(plan.get_waves()[0].get_node_indices(), &vec![0, 1, 3]);
    assert_eq!(plan.get_waves()[1].get_node_indices(), &vec![2]);
    assert_eq!(plan.get_waves()[2].get_node_indices(), &vec![4]);
    assert_eq!(plan.get_waves()[3].get_node_indices(), &vec![5, 6]);
    assert_eq!(plan.get_nodes()[2].get_dependencies(), &vec![0, 1]);
    assert_eq!(plan.get_nodes()[4].get_dependencies(), &vec![2, 3]);

    let cyclic: Vec<ToolCallDescriptor> = vec![
        make_desc(
            0,
            "a",
            "read_file",
            ToolConcurrencyMode::ParallelRead,
            None,
            Vec::new(),
            vec!["b".to_string()],
        ),
        make_desc(
            1,
            "b",
            "read_file",
            ToolConcurrencyMode::ParallelRead,
            None,
            Vec::new(),
            vec!["a".to_string()],
        ),
    ];
    assert!(ToolExecutionPlan::compile(cyclic, ToolScheduleConfig::default()).is_err());

    assert_eq!(
        ToolResourceKey::classify_mcp_tool("mcp__github__get_issue"),
        ToolConcurrencyMode::ParallelRead
    );
    assert_eq!(
        ToolResourceKey::classify_mcp_tool("mcp__github__create_pr"),
        ToolConcurrencyMode::ResourceWrite
    );
    assert_eq!(
        ToolResourceKey::classify_mcp_tool("mcp__db__drop_table"),
        ToolConcurrencyMode::ExclusiveBarrier
    );
    assert_eq!(
        ToolResourceKey::classify_mcp_tool("mcp__custom__mystery_op"),
        ToolConcurrencyMode::ResourceWrite
    );
    assert_eq!(
        ToolResourceKey::normalize_path("./src\\sub/../main.rs"),
        "src/main.rs"
    );
    let serial_plan: ToolExecutionPlan = ToolExecutionPlan::compile(
        vec![
            make_desc(
                0,
                "s0",
                "read_file",
                ToolConcurrencyMode::ParallelRead,
                None,
                Vec::new(),
                Vec::new(),
            ),
            make_desc(
                1,
                "s1",
                "read_file",
                ToolConcurrencyMode::ParallelRead,
                None,
                Vec::new(),
                Vec::new(),
            ),
        ],
        ToolScheduleConfig::new(4, 2, false),
    )
    .unwrap();
    assert_eq!(serial_plan.get_waves().len(), 2);
    assert_eq!(serial_plan.get_nodes()[1].get_dependencies(), &vec![0]);

    let dir_file_plan: ToolExecutionPlan = ToolExecutionPlan::compile(
        vec![
            make_desc(
                0,
                "d0",
                "list_directory",
                ToolConcurrencyMode::ParallelRead,
                None,
                vec![ToolResourceAccess::new(
                    ToolResourceKey::DirectoryPath("src".to_string()),
                    ResourceAccessKind::SharedRead,
                )],
                Vec::new(),
            ),
            make_desc(
                1,
                "d1",
                "write_file",
                ToolConcurrencyMode::ResourceWrite,
                None,
                vec![ToolResourceAccess::new(
                    ToolResourceKey::FilePath("src/new.rs".to_string()),
                    ResourceAccessKind::ExclusiveWrite,
                )],
                Vec::new(),
            ),
            make_desc(
                2,
                "d2",
                "get_dynamic_ui_state",
                ToolConcurrencyMode::ParallelRead,
                None,
                vec![ToolResourceAccess::new(
                    ToolResourceKey::DynamicUiApp("app1".to_string()),
                    ResourceAccessKind::SharedRead,
                )],
                Vec::new(),
            ),
            make_desc(
                3,
                "d3",
                "run_dynamic_logic",
                ToolConcurrencyMode::ResourceWrite,
                None,
                vec![ToolResourceAccess::new(
                    ToolResourceKey::DynamicUiApp("app1".to_string()),
                    ResourceAccessKind::ExclusiveWrite,
                )],
                vec!["0".to_string()],
            ),
        ],
        ToolScheduleConfig::default(),
    )
    .unwrap();
    assert_eq!(dir_file_plan.get_nodes()[1].get_dependencies(), &vec![0]);
    assert_eq!(dir_file_plan.get_nodes()[3].get_dependencies(), &vec![0, 2]);

    let invalid_dep: Vec<ToolCallDescriptor> = vec![make_desc(
        0,
        "x0",
        "read_file",
        ToolConcurrencyMode::ParallelRead,
        None,
        Vec::new(),
        vec!["missing_id".to_string()],
    )];
    assert!(ToolExecutionPlan::compile(invalid_dep, ToolScheduleConfig::default()).is_err());

    let self_cycle: Vec<ToolCallDescriptor> = vec![make_desc(
        0,
        "x0",
        "read_file",
        ToolConcurrencyMode::ParallelRead,
        None,
        Vec::new(),
        vec!["x0".to_string()],
    )];
    assert!(ToolExecutionPlan::compile(self_cycle, ToolScheduleConfig::default()).is_err());
}
