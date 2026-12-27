use super::*;
use std::io::Cursor;

#[test]
fn only_regular_stage_zero_entries_are_accepted() {
    let oid = "a".repeat(40);
    let ok = format!("100644 {oid} 0\ttools/example page.md");
    assert_eq!(
        record(ok.as_bytes(), true),
        Some(("tools/example page.md", Some(oid.as_str())))
    );
    for raw in [
        format!("120000 {oid} 0\tlink.md"),
        format!("160000 {oid} 0\tmodule"),
        format!("100644 {oid} 2\tconflict.md"),
        "100644 HEAD 0\tfake.md".to_string(),
    ] {
        assert!(record(raw.as_bytes(), true).is_none());
    }
    assert!(record(&[0xff], false).is_none());
    assert!(!privacy::source_name(
        record(ok.as_bytes(), false).unwrap().0
    ));
}

#[test]
fn staged_and_current_content_are_independent() {
    let oid = "a".repeat(40);
    let raw = [b'x', 0, b'x', b'\n'];
    let mut response = format!("{oid} blob 3\n{oid} blob 3\n").into_bytes();
    response.extend(raw);
    let mut requests = Vec::new();
    let data = blob(&mut requests, &mut Cursor::new(response), &oid).unwrap();
    assert_eq!(requests, format!("info {oid}\ncontents {oid}\n").as_bytes());
    assert!(privacy::inspect(&data).is_err());
    assert!(privacy::inspect(b"clean working copy").is_ok());
    let mut output = Cursor::new(format!("{oid} blob {}\n", LIMIT + 1));
    let mut input = Vec::new();
    assert!(blob(&mut input, &mut output, &oid).is_err());
    assert_eq!(input, format!("info {oid}\n").as_bytes());
    let mut output = Cursor::new(format!("{oid} blob 3\n{oid} blob 3\nxx"));
    assert!(blob(&mut Vec::new(), &mut output, &oid).is_err());
}

#[test]
fn reject_private_paths_before_opening_them() {
    for name in [
        ".env.example",
        "tools/.env",
        "docs/userdata/x.md",
        "apps/release.JKS",
        "crates/../notes.md",
        "/docs/x.md",
        "tools/out.bin",
        "apps/tool.EXE",
        "tools/data.nds",
        "docs/data.dsv",
        "docs/example.sav.md",
        "tools/trace-2026.json",
        "docs/x.local.json",
        "target/debug/copy.rs",
        "apps/demo.png",
        "tools/export.perfetto-trace",
        "docs/name\nsecond.md",
        "docs/test.md:stream",
        "private/inventory.md",
        "crates/a//b.rs",
    ] {
        assert!(!privacy::source_name(name));
    }
    for name in [
        ".cargo/config.toml",
        "Cargo.lock",
        "experiments/trace-probe/src/main.rs",
        "docs/examples/custom.json",
        "docs/research/REFERENCES.md",
        "docs/Essai été.md",
    ] {
        assert!(privacy::source_name(name));
    }
}

#[test]
fn never_echo_credential_or_sensitive_content() {
    let marker = "sensitive".repeat(4);
    let mut report = Report::default();
    let mut examples = vec![
        format!("D:{}Users/{marker}/input", "/"),
        format!("D:{}Work/{marker}/input", "/"),
        format!("c:{}USERS\\{marker}\\input", "\\\\"),
        format!("{}EC PRIVATE {}{marker}", "-----BEGIN ", "KEY-----"),
        format!("{}={marker}", "api_key"),
        format!("https://test:{marker}{}invalid.test", "@"),
        format!(r#"{{"{}":[{{"value":"{marker}"}}]}}"#, "traceEvents"),
        format!("note\n{marker}\0"),
    ];
    for prefix in ["ghp_", "github_pat_", "glpat-", "sk-", "AKIA", "xoxb-"] {
        let token = format!("{prefix}{marker}");
        assert!(!privacy::source_name(&format!("docs/{token}.md")));
        examples.push(token);
    }
    for text in &examples {
        assert!(report.content("tracked #3", text.as_bytes()).is_none());
    }
    assert_eq!(report.failures, examples.len());
    assert!(!report.details.join(" ").contains(&marker));
    assert!(privacy::inspect(&[0xff, 0x11]).is_err());
    assert!(privacy::inspect("Texte français. https://example.test/guide\n".as_bytes()).is_ok());
}

fn example(source: &str) -> (Report, usize) {
    let mut pages = BTreeMap::new();
    for (name, body) in [
        ("README.md", source),
        ("docs/decisions/ADR-0001-choice.md", "Décision documentée."),
        (
            "docs/experiments/EXP-0001-probe.md",
            "Expérience documentée.",
        ),
        (
            "docs/été 1.md",
            "# Vue\n\nContenu\n## À l’épreuve\n<a id=\"personnalise\"></a>\n## Vue",
        ),
    ] {
        pages.insert(name.to_string(), markdown::parse(body, name.to_string()));
    }
    let mut files: BTreeSet<_> = pages.keys().cloned().collect();
    files.insert("tools/mod.rs".to_string());
    let mut report = Report::default();
    let count = markdown::validate(&files, &pages, &BTreeSet::new(), &mut report);
    (report, count)
}

#[test]
fn local_links_include_directories_percent_encoding_and_french_anchors() {
    let (report, count) = example(
        "# Exemple\n\n[Sommaire](#exemple) [Dossier](docs/) [Code](tools/mod.rs#L1)\n\
         [Texte](docs/%C3%A9t%C3%A9%201.md#à-lépreuve) [Autre](<docs/été 1.md#vue-1>)\n\
         [Nom]: docs/été%201.md#personnalise\n[Site](https://example.test/a_(b))",
    );
    assert_eq!(report.failures, 0);
    assert_eq!(count, 6);
}

#[test]
fn skip_code_fences_comments_and_inline_examples() {
    let (report, count) = example(
        "Exemples\n````rust\n[err](missing)\n```\n[err](missing)\n````\n~~~\n[err](missing)\n~~~\n\
         <!-- [err](missing)\n[err](missing) -->\n`[err](missing)` [ok](tools/)\n",
    );
    assert_eq!(report.failures, 0);
    assert_eq!(count, 1);
}

#[test]
fn diagnostics_redact_untrusted_targets_and_do_not_follow_host_paths() {
    let (report, count) = example(
        "Texte\n![image](sensitive.png) [link](../sensitive.md) [doc](README.md#sensitive)\n\
         [other](%2e%2e/sensitive) [case](Tools/mod.rs) [root](/sensitive)\n\
         [private](file:///sensitive) [malformed](sensitive%zz) [file](README.md/)",
    );
    assert_eq!(count, 9);
    assert_eq!(report.failures, count);
    assert!(!report.details.join(" ").contains("sensitive"));
}

#[test]
fn complete_matrix_and_nonempty_pages_required() {
    let required = required();
    assert_eq!(required.len(), 73);
    let mut report = Report::default();
    markdown::validate(&BTreeSet::new(), &BTreeMap::new(), &required, &mut report);
    assert_eq!(report.failures, 75);
    for text in [
        "",
        "# Titre",
        "# Titre\n\nTODO",
        "<!-- contenu -->",
        "~~~\ntexte\n~~~",
    ] {
        assert_eq!(example(text).0.failures, 1);
    }
}

#[test]
fn complete_usable_set_passes_without_reading_disk() {
    let required = required();
    let mut files = required.clone();
    files.insert("docs/decisions/ADR-0001-lab.md".to_string());
    files.insert("docs/experiments/EXP-0001-lab.md".to_string());
    let pages = files
        .iter()
        .map(|name| {
            let body = if name == "README.md" {
                "Voir [dossier](docs/) et [état](docs/PROJECT_STATUS.md#résultat)."
            } else {
                "# Résultat\n\nTexte de contrôle."
            };
            (name.clone(), markdown::parse(body, name.clone()))
        })
        .collect();
    let mut report = Report::default();
    assert_eq!(
        markdown::validate(&files, &pages, &required, &mut report),
        2
    );
    assert_eq!(report.failures, 0);
}
