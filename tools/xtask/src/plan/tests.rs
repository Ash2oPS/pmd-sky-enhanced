use super::*;

fn task(id: &str, status: &str, deps: &[&str]) -> Task {
    Task {
        id: id.into(),
        title: "One".into(),
        description: "Work".into(),
        objective: "Aim".into(),
        priority: "P0".into(),
        status: status.into(),
        milestone: "M00".into(),
        dependencies: deps.iter().map(|d| d.to_string()).collect(),
        domain: "Tools".into(),
        prerequisites: "Host".into(),
        approach: "Method".into(),
        files: vec!["tools".into()],
        complexity: "M".into(),
        uncertainty: "medium".into(),
        risks: "Failure".into(),
        performance: "CPU".into(),
        acceptance: "Pass".into(),
        validation: "Cargo".into(),
        evidence: "Results".into(),
        proofs: if status == "DONE" {
            vec!["README.md".into()]
        } else {
            vec![]
        },
        docs: vec!["docs/BUILD.md".into()],
        sections: (1..=38).collect(),
        features: vec!["foo".into()],
        blocker: None,
    }
}

fn first() -> Plan {
    Plan {
        version: 1,
        milestones: vec![Milestone {
            id: "M00".into(),
            title: "First".into(),
            exit: "Result".into(),
        }],
        tasks: vec![
            task("AUX-001", "DONE", &[]),
            task("AUX-002", "READY", &["AUX-001"]),
            task("AUX-003", "BACKLOG", &["AUX-002"]),
        ],
    }
}

#[test]
fn ready_requires_completed_dependencies_and_evidence() {
    let mut p = first();
    p.validate().unwrap();
    assert_eq!(p.selected("READY")[0].id, "AUX-002");
    assert!(p.available().is_empty());
    p.tasks[0].proofs.clear();
    assert!(p.validate().is_err());
    p.tasks[0].status = "REVIEW".into();
    assert!(p.validate().is_err());
    p.tasks[1].status = "BACKLOG".into();
    p.validate().unwrap();
}

#[test]
fn rejects_cycles_unknown_edges_future_milestones_and_duplicates() {
    let mut p = first();
    p.tasks[1].status = "BACKLOG".into();
    p.tasks[1].dependencies = vec!["AUX-003".into()];
    assert!(p.validate().unwrap_err().to_string().contains("Cycle"));
    p.tasks[1].dependencies = vec!["AUX-404".into()];
    assert!(p.validate().is_err());
    p.tasks[1].dependencies.clear();
    p.milestones.push(Milestone {
        id: "M01".into(),
        title: "Next".into(),
        exit: "Done".into(),
    });
    p.tasks[1].milestone = "M01".into();
    assert!(p.validate().is_err());
    p.tasks[2].milestone = "M01".into();
    p.validate().unwrap();
    p.tasks[2].dependencies.push("AUX-002".into());
    assert!(p.validate().is_err());
    let mut p = first();
    p.tasks[2].id = "AUX-001".into();
    assert!(p.validate().is_err());
}

#[test]
fn reject_invalid_labels_unmanaged_paths_and_empty_blockers() {
    let mut p = first();
    for bad in ["legacy", "MOD-12", "A-001", "MOD-000", "M4-001", "UP-0111"] {
        assert!(!valid_id(bad));
    }
    for bad in [
        "docs/../README.md",
        "apps/private/key.md",
        "//root",
        "tools/./foo",
        "target/report.txt",
        "foo/bar.rs",
    ] {
        assert!(!local_path(bad));
    }
    for bad in ["ON_HOLD", "BLOCKED", "Done"] {
        p.tasks[2].status = bad.into();
        assert!(p.validate().is_err());
    }
    p.tasks[2].status = "BLOCKED".into();
    p.tasks[2].blocker = Some(" ".into());
    assert!(p.validate().is_err());
    p.tasks[2].blocker = Some("Pending device".into());
    p.validate().unwrap();
    p.tasks[2].priority = "P4".into();
    assert!(p.validate().is_err());
    assert!(
        serde_json::from_str::<Plan>(r#"{"version":1,"milestones":[],"tasks":[],"other":true}"#)
            .is_err()
    );
}

#[test]
fn checks_section_and_registry_coverage_in_both_directions() {
    let mut p = first();
    p.coverage(&["foo"]).unwrap();
    assert!(p.coverage(&[]).is_err());
    assert!(p.coverage(&["foo", "bar"]).is_err());
    for t in &mut p.tasks {
        t.sections.pop();
    }
    assert!(p.coverage(&["foo"]).is_err());
}

#[test]
fn views_have_deterministic_order_and_distinguish_unrefined_work() {
    let mut p = first();
    p.tasks[1].priority = "P2".into();
    p.tasks.push(task("AUX-004", "READY", &[]));
    p.tasks.push(task("AUX-005", "BACKLOG", &[]));
    p.tasks.push(task("AUX-006", "READY", &[]));
    p.validate().unwrap();
    let t = p.todo().unwrap();
    assert!(t.find("AUX-004").unwrap() < t.find("AUX-002").unwrap());
    assert!(t.find("AUX-004").unwrap() < t.find("AUX-006").unwrap());
    assert_eq!(p.available()[0].id, "AUX-005");
    assert_eq!(p.backlog().unwrap(), p.backlog().unwrap());
    assert!(p.backlog().unwrap().contains("[AUX-001](#aux-001)"));
}

#[test]
fn all_markdown_tables_have_consistent_column_counts() {
    let mut width = None;
    for line in first().backlog().unwrap().lines() {
        if line.starts_with('|') {
            let count = line.matches('|').count();
            assert_eq!(count, *width.get_or_insert(count), "{line}");
        } else {
            width = None;
        }
    }
}

#[test]
fn cannot_replace_unmanaged_source_with_a_generated_view() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    let source = fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    assert!(!needs_update(path, &source, false).unwrap());
    assert!(needs_update(path, "unexpected", false).is_err());
    assert!(needs_update(path, "unexpected", true).is_err());
}
