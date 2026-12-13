//! Offline fixture for selection, profile storage and a real investigation case round-trip.
use reprodeck_core::{
    bug_hunter::analyze_failures,
    context_compiler::{compile_context, ContextRequest},
    db::init_db,
    project_health::{
        save_report, HealthCheckResult, HealthCheckStatus, HealthRunStatus, ProjectHealthReport,
    },
    project_intelligence::{
        analyze_project, load_profile, save_profile, ProjectCommandKind, ProjectGitState,
        ProjectProfile,
    },
    root_cause::{create_case, load_case},
};
use std::{fs, time::Instant};
use tempfile::tempdir;

// Describe a failure without invoking any project command or opening a Git repository.
fn synthetic_report(profile: &ProjectProfile) -> ProjectHealthReport {
    ProjectHealthReport {
        id: "synthetic-report".into(),
        root_path: profile.root_path.clone(),
        project_name: profile.name.clone(),
        base_commit: "0".repeat(40),
        started_at: 1,
        finished_at: 2,
        status: HealthRunStatus::ProblemsFound,
        original_unchanged: true,
        source_had_local_changes: false,
        checks: vec![HealthCheckResult {
            id: "check-1".into(),
            command_id: "test-1".into(),
            label: "Widget fixture".into(),
            kind: ProjectCommandKind::Test,
            executable: "synthetic-fixture-only".into(),
            args: vec![],
            status: HealthCheckStatus::Failed,
            exit_code: Some(1),
            duration_ms: 1,
            stdout_preview: String::new(),
            stderr_preview: "Widget assertion failed".into(),
            stdout_truncated: false,
            stderr_truncated: false,
            evidence_id: "evidence-1".into(),
            summary: "Widget assertion failed".into(),
        }],
        problems: vec![],
    }
}

fn process_peak() -> String {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find_map(|line| line.strip_prefix("VmHWM:").map(|s| s.trim().to_owned()))
        })
        .unwrap_or_else(|| "not available".into())
}

#[test]
#[ignore = "writes up to 20001 tiny fixture files; run explicitly"]
fn large_context() {
    let tiers = [100, 1500, 20_001];
    let only = std::env::var("REPRODECK_BENCH_FILES")
        .ok()
        .map(|s| s.parse::<usize>().expect("numeric tier"));
    if let Some(count) = only {
        assert!(tiers.contains(&count), "expected 100, 1500 or 20001");
    }
    for count in tiers {
        if only.is_some_and(|n| n != count) {
            continue;
        }
        let directory = tempdir().unwrap();
        let root = directory.path().join("fixture");
        fs::create_dir(&root).unwrap();
        let body = "fn sample_widget() {}\n".repeat(10);
        for i in 0..count {
            fs::write(root.join(format!("module_{i:05}.rs")), &body).unwrap();
        }
        let mut db = init_db(&directory.path().join("profile.sqlite")).unwrap();
        let start = Instant::now();
        let profile = analyze_project(&root).unwrap();
        let scan = start.elapsed();
        let start = Instant::now();
        let packet = compile_context(&root, &ContextRequest::bounded("widget", 5, 8000)).unwrap();
        let selection = start.elapsed();
        let start = Instant::now();
        save_profile(&db, &profile).unwrap();
        let write = start.elapsed();
        let start = Instant::now();
        let read_back = load_profile(&db, &profile.root_path).unwrap();
        let read = start.elapsed();
        assert_eq!(read_back.as_ref(), Some(&profile));
        assert_eq!(packet.stats.files_ranked, count.min(20_000));
        assert_eq!(packet.stats.candidate_scan_truncated, count > 20_000);
        assert!(packet.stats.packet_truncated);
        assert_eq!(packet.snippets.len(), 5);
        assert!(packet.stats.selected_chars <= 8_000);
        // Only the recorded metadata is synthetic; the storage and analysis APIs are real.
        let report = synthetic_report(&profile);
        let mut case_profile = profile;
        case_profile.git = Some(ProjectGitState {
            root_path: report.root_path.clone(),
            branch: "fixture".into(),
            head_commit: Some(report.base_commit.clone()),
            is_dirty: false,
            changed_files: vec![],
        });
        save_report(&mut db, &report).unwrap();
        let analysis = analyze_failures(&report, &[]);
        assert_eq!(analysis.clusters.len(), 1);
        let start = Instant::now();
        let case = create_case(&db, &case_profile, &report, &analysis.clusters[0]).unwrap();
        let case_write = start.elapsed();
        let start = Instant::now();
        let restored = load_case(&db, &case.id).unwrap();
        let case_read = start.elapsed();
        assert_eq!(case, restored);
        assert_eq!(case.evidence_ids, ["evidence-1"]);
        eprintln!(
            "files={count} scan={scan:?} selection={selection:?} profile_write={write:?} profile_read={read:?} case_create={case_write:?} case_read={case_read:?} process_peak={}",
            process_peak()
        );
    }
}
