use super::*;

#[test]
fn sparse_index_router_upsert_query_remove_and_clear() {
    let mut router: SparseIndexRouter = SparseIndexRouter::new();
    assert!(router.is_empty());
    assert_eq!(router.len(), 0);
    router.upsert("tool-git", "git commit push branch status diff repository");
    router.upsert("tool-voice", "speech audio microphone transcribe tts stt");
    router.upsert("tool-cjk", "深度搜索工作区代码文件检索分析工具");
    assert!(!router.is_empty());
    assert_eq!(router.len(), 3);
    let git_hits: Vec<SparseSearchHit> = router.query("git branch diff", 1, 2);
    assert!(!git_hits.is_empty());
    assert_eq!(git_hits[0].get_id(), "tool-git");
    assert!(git_hits[0].get_overlap() > 0);
    assert!(git_hits[0].get_score_bps() > 0);
    let cjk_hits: Vec<SparseSearchHit> = router.query("搜索工作区代码", 1, 2);
    assert!(!cjk_hits.is_empty());
    assert_eq!(cjk_hits[0].get_id(), "tool-cjk");
    router.upsert("tool-git", "database postgres sql migration schema query");
    assert_eq!(router.len(), 3);
    let updated_hits: Vec<SparseSearchHit> = router.query("postgres sql schema", 1, 2);
    assert!(!updated_hits.is_empty());
    assert_eq!(updated_hits[0].get_id(), "tool-git");
    assert!(router.remove("tool-voice"));
    assert!(!router.remove("tool-voice"));
    assert_eq!(router.len(), 2);
    router.clear();
    assert!(router.is_empty());
    assert_eq!(router.len(), 0);
    assert!(router.query("postgres sql", 1, 5).is_empty());
}

#[test]
fn sparse_index_router_query_batch_returns_aligned_results_and_backend() {
    let mut router: SparseIndexRouter = SparseIndexRouter::new();
    router.upsert("doc-rust", "rust cargo clippy borrow checker ownership");
    router.upsert("doc-wasm", "webassembly wasm32 browser canvas webgpu");
    router.upsert("doc-zh", "本地隐私导出脱敏密钥清理报告");
    let queries: [&str; 4] = [
        "cargo clippy ownership",
        "wasm32 webgpu canvas",
        "隐私导出脱敏",
        "",
    ];
    let (batch_hits, backend): (Vec<Vec<SparseSearchHit>>, SparseBackendKind) =
        router.query_batch(&queries, 1, 2);
    assert_eq!(batch_hits.len(), 4);
    assert!(!batch_hits[0].is_empty());
    assert_eq!(batch_hits[0][0].get_id(), "doc-rust");
    assert!(!batch_hits[1].is_empty());
    assert_eq!(batch_hits[1][0].get_id(), "doc-wasm");
    assert!(!batch_hits[2].is_empty());
    assert_eq!(batch_hits[2][0].get_id(), "doc-zh");
    assert!(batch_hits[3].is_empty());
    assert!(matches!(
        backend,
        SparseBackendKind::CpuSingle | SparseBackendKind::CpuMulti | SparseBackendKind::Gpu
    ));
    assert_eq!(router.compute_mode(), SparseComputeMode::Auto);
    let mut cpu_router: SparseIndexRouter =
        SparseIndexRouter::with_compute_mode(SparseComputeMode::Cpu);
    assert_eq!(cpu_router.compute_mode(), SparseComputeMode::Cpu);
    cpu_router.upsert("doc-rust", "rust cargo clippy borrow checker ownership");
    let (cpu_hits, cpu_backend): (Vec<Vec<SparseSearchHit>>, SparseBackendKind) =
        cpu_router.query_batch(&["cargo clippy ownership"], 1, 2);
    assert_eq!(cpu_backend, SparseBackendKind::CpuSingle);
    assert_eq!(cpu_hits[0][0].get_id(), "doc-rust");
    let single_router: SparseIndexRouter =
        SparseIndexRouter::with_compute_mode(SparseComputeMode::CpuSingle);
    assert_eq!(single_router.compute_mode(), SparseComputeMode::CpuSingle);
    let gpu_router: SparseIndexRouter =
        SparseIndexRouter::with_compute_mode(SparseComputeMode::Gpu);
    assert_eq!(gpu_router.compute_mode(), SparseComputeMode::Gpu);
}

#[test]
fn engram_memory_index_observe_recall_cjk_and_english() {
    let mut index: EngramMemoryIndex = EngramMemoryIndex::new();
    assert!(index.is_empty());
    assert_eq!(index.len(), 0);
    let c1: Option<String> = index.observe_entry(
        "mem-rust",
        "architecture",
        "euv-agent uses deterministic sparse engram memory indexing",
    );
    assert!(c1.is_none());
    let c2: Option<String> = index.observe_entry(
        "mem-zh",
        "preference",
        "用户偏好使用深色主题并开启本地语音识别功能",
    );
    assert!(c2.is_none());
    assert!(!index.is_empty());
    assert!(index.len() >= 2);
    let en_hits: Vec<EngramRecallHit> = index.recall_text("sparse engram memory", 3);
    assert!(!en_hits.is_empty());
    assert!(en_hits[0].get_text().contains("sparse engram"));
    assert!(en_hits[0].get_score_bps() > 0);
    assert_eq!(en_hits[0].get_tag(), "architecture");
    let zh_hits: Vec<EngramRecallHit> = index.recall_text("深色主题 本地语音识别", 3);
    assert!(!zh_hits.is_empty());
    assert!(zh_hits[0].get_text().contains("深色主题"));
    assert_eq!(zh_hits[0].get_tag(), "preference");
    index.clear();
    assert!(index.is_empty());
    assert_eq!(index.len(), 0);
}

#[test]
fn engram_memory_index_strict_grounding_and_conflict_detection() {
    let mut index: EngramMemoryIndex = EngramMemoryIndex::new();
    let initial: Option<String> = index.observe_fact("rust_edition", "is", "2024");
    assert!(initial.is_none());
    let same_again: Option<String> = index.observe_fact("rust_edition", "is", "2024");
    assert!(same_again.is_none());
    let grounded: GroundedPreCheckResult = index.ask_grounded("rust_edition is ?");
    assert_eq!(grounded.get_verdict(), GroundedVerdictKind::Grounded);
    assert_eq!(grounded.get_answer(), "2024");
    assert!(grounded.get_confidence_bps() > 0);
    assert!(!grounded.get_citations().is_empty());
    assert!(grounded.get_abstain_reason().is_empty());
    let unknown: GroundedPreCheckResult = index.ask_grounded("quantum_reactor_status is ?");
    assert_eq!(unknown.get_verdict(), GroundedVerdictKind::Unknown);
    assert!(unknown.get_answer().is_empty());
    assert!(!unknown.get_abstain_reason().is_empty());
    let pre_conflict: Option<String> = index.check_claim_conflict("rust_edition", "is", "2021");
    assert!(pre_conflict.is_some());
    let write_conflict: Option<String> = index.observe_fact("rust_edition", "is", "2021");
    assert!(write_conflict.is_some());
    let contradicted: GroundedPreCheckResult = index.ask_grounded("rust_edition is ?");
    assert_eq!(
        contradicted.get_verdict(),
        GroundedVerdictKind::Contradicted
    );
    assert!(!contradicted.get_conflict_detail().is_empty());
    let entry_ok: Option<String> = index.observe_entry("pref-1", "ui", "theme: dark");
    assert!(entry_ok.is_none());
    let entry_conflict: Option<String> = index.observe_entry("pref-2", "ui", "theme = light");
    assert!(entry_conflict.is_some());
    let zh_ok: Option<String> = index.observe_entry("zh-1", "ui", "默认语言 是 中文");
    assert!(zh_ok.is_none());
    let zh_conflict: Option<String> = index.observe_entry("zh-2", "ui", "默认语言 是 英文");
    assert!(zh_conflict.is_some());
}

#[test]
fn engram_memory_index_consolidate_and_bytes_roundtrip() {
    let mut index: EngramMemoryIndex = EngramMemoryIndex::new();
    let _: Option<String> = index.observe_fact("workspace", "uses", "cargo");
    let _: Option<String> = index.observe_entry(
        "note-1",
        "ops",
        "always verify wasm32 target before publishing",
    );
    let consolidated: usize = index.consolidate();
    assert!(consolidated >= 1);
    let bytes: Vec<u8> = index.to_bytes().expect("valid snapshot should encode");
    assert!(!bytes.is_empty());
    let restored: EngramMemoryIndex =
        EngramMemoryIndex::from_bytes(&bytes).expect("valid snapshot should decode");
    assert_eq!(restored.len(), index.len());
    let verdict: GroundedPreCheckResult = restored.ask_grounded("workspace uses ?");
    assert_eq!(verdict.get_verdict(), GroundedVerdictKind::Grounded);
    assert_eq!(verdict.get_answer(), "cargo");
    let hits: Vec<EngramRecallHit> = restored.recall_text("verify wasm32 target", 2);
    assert!(!hits.is_empty());
    assert!(hits[0].get_text().contains("wasm32"));
    assert!(EngramMemoryIndex::from_bytes(&[]).is_err());
    assert!(EngramMemoryIndex::from_bytes(b"corrupt-engram-bytes").is_err());
    let mut tampered: Vec<u8> = bytes.clone();
    if let Some(last) = tampered.last_mut() {
        *last ^= 0xFF;
    }
    assert!(EngramMemoryIndex::from_bytes(&tampered).is_err());
}

#[test]
fn engram_memory_index_exchange_jsonl_tsv_and_export_records() {
    let mut source: EngramMemoryIndex = EngramMemoryIndex::new();
    let _: Option<String> = source.observe_fact("client", "renders_with", "euv");
    let _: Option<String> = source.observe_entry(
        "note-sec",
        "security",
        "scrub bearer tokens before exporting archives",
    );
    let records: Vec<EngramExportRecord> = source.export_records();
    assert!(records.len() >= 2);
    let has_fact: bool = records.iter().any(|record: &EngramExportRecord| {
        record.get_subject() == "client"
            && record.get_relation() == "renders_with"
            && record.get_object() == "euv"
    });
    let has_text: bool = records.iter().any(|record: &EngramExportRecord| {
        record.get_text().contains("scrub bearer tokens") && record.get_tag() == "security"
    });
    assert!(has_fact);
    assert!(has_text);
    let jsonl_from_records: String =
        EngramMemoryIndex::serialize_export_records(&records, EngramExchangeFormat::Jsonl)
            .expect("jsonl serialization should succeed");
    assert!(jsonl_from_records.contains("renders_with"));
    assert!(jsonl_from_records.contains("scrub bearer tokens"));
    let jsonl: String = source
        .export_exchange_string(EngramExchangeFormat::Jsonl)
        .expect("jsonl export should succeed");
    let tsv: String = source
        .export_exchange_string(EngramExchangeFormat::Tsv)
        .expect("tsv export should succeed");
    assert!(jsonl.contains("renders_with"));
    assert!(tsv.contains("renders_with"));
    let mut imported_jsonl: EngramMemoryIndex = EngramMemoryIndex::new();
    let count_jsonl: usize =
        imported_jsonl.import_exchange_str(&jsonl, EngramExchangeFormat::Jsonl);
    assert!(count_jsonl >= 2);
    let check_jsonl: GroundedPreCheckResult = imported_jsonl.ask_grounded("client renders_with ?");
    assert_eq!(check_jsonl.get_verdict(), GroundedVerdictKind::Grounded);
    assert_eq!(check_jsonl.get_answer(), "euv");
    let mut imported_tsv: EngramMemoryIndex = EngramMemoryIndex::new();
    let count_tsv: usize = imported_tsv.import_exchange_str(&tsv, EngramExchangeFormat::Tsv);
    assert!(count_tsv >= 2);
    let check_tsv: GroundedPreCheckResult = imported_tsv.ask_grounded("client renders_with ?");
    assert_eq!(check_tsv.get_verdict(), GroundedVerdictKind::Grounded);
    assert_eq!(check_tsv.get_answer(), "euv");
}

#[test]
fn palette_sparse_matcher_bilingual_cjk_and_english_queries() {
    let expanded_theme: String = PaletteSparseMatcher::expand_bilingual_query("深色");
    assert!(expanded_theme.contains("dark"));
    assert!(expanded_theme.contains("theme"));
    let expanded_swarm: String = PaletteSparseMatcher::expand_bilingual_query("多代理");
    assert!(expanded_swarm.contains("swarm"));
    let mut matcher: PaletteSparseMatcher = PaletteSparseMatcher::new();
    matcher.register(
        "cmd-theme",
        "Toggle Dark Theme",
        "appearance color mode dark light",
    );
    matcher.register(
        "cmd-memory",
        "Open Memory Panel",
        "memory remember recall knowledge",
    );
    matcher.register(
        "cmd-search",
        "Workspace DeepSearch",
        "deepsearch search workspace grep",
    );
    matcher.register(
        "cmd-voice",
        "Toggle Voice Assistant",
        "voice stt tts audio microphone",
    );
    matcher.register(
        "cmd-swarm",
        "Open Swarm Orchestrator",
        "swarm agents parallel workers",
    );
    matcher.register(
        "cmd-new",
        "New Clean Session",
        "new clear session reset chat",
    );
    let theme_hits: Vec<SparseSearchHit> = matcher.match_query("切换暗色主题", 2);
    assert!(!theme_hits.is_empty());
    assert_eq!(theme_hits[0].get_id(), "cmd-theme");
    let memory_hits: Vec<SparseSearchHit> = matcher.match_query("打开记忆回忆", 2);
    assert!(!memory_hits.is_empty());
    assert_eq!(memory_hits[0].get_id(), "cmd-memory");
    let search_hits: Vec<SparseSearchHit> = matcher.match_query("查找工作区", 2);
    assert!(!search_hits.is_empty());
    assert_eq!(search_hits[0].get_id(), "cmd-search");
    let voice_hits: Vec<SparseSearchHit> = matcher.match_query("语音声音", 2);
    assert!(!voice_hits.is_empty());
    assert_eq!(voice_hits[0].get_id(), "cmd-voice");
    let swarm_hits: Vec<SparseSearchHit> = matcher.match_query("蜂群多代理", 2);
    assert!(!swarm_hits.is_empty());
    assert_eq!(swarm_hits[0].get_id(), "cmd-swarm");
    let new_hits: Vec<SparseSearchHit> = matcher.match_query("清除新建", 2);
    assert!(!new_hits.is_empty());
    assert_eq!(new_hits[0].get_id(), "cmd-new");
    let mut cpu_matcher: PaletteSparseMatcher =
        PaletteSparseMatcher::with_compute_mode(SparseComputeMode::Cpu);
    cpu_matcher.register(
        "cmd-theme",
        "Toggle Dark Theme",
        "appearance color mode dark light",
    );
    let cpu_theme_hits: Vec<SparseSearchHit> = cpu_matcher.match_query("切换暗色主题", 2);
    assert!(!cpu_theme_hits.is_empty());
    assert_eq!(cpu_theme_hits[0].get_id(), "cmd-theme");
    let mem_cpu: EngramMemoryIndex =
        EngramMemoryIndex::with_config(BrainConfig::with_compute_mode(ComputeMode::Cpu))
            .expect("valid brain config");
    assert!(mem_cpu.is_empty());
}

#[test]
fn engram_index_public_types_are_send_and_sync() {
    fn assert_send_sync<T>()
    where
        T: Send + Sync,
    {
    }
    assert_send_sync::<SparseBackendKind>();
    assert_send_sync::<SparseComputeMode>();
    assert_send_sync::<ComputeMode>();
    assert_send_sync::<BrainConfig>();
    assert_send_sync::<SparseSearchHit>();
    assert_send_sync::<SparseIndexRouter>();
    assert_send_sync::<GroundedVerdictKind>();
    assert_send_sync::<GroundedPreCheckResult>();
    assert_send_sync::<EngramRecallHit>();
    assert_send_sync::<EngramExchangeFormat>();
    assert_send_sync::<EngramExportRecord>();
    assert_send_sync::<EngramMemoryIndex>();
    assert_send_sync::<PaletteSparseMatcher>();
}
