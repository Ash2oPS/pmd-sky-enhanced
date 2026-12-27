//! Deterministic work planning. No timestamps, external calls or implicit edits.
use crate::Result;
use serde::Deserialize;
use sky_core::config::REGISTRY;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write;
use std::fs;
use std::path::Path;

#[cfg(test)]
mod tests;

const SOURCE: &str = "docs/planning/backlog.json";
const TODO: &str = "TODO.md";
const BACKLOG: &str = "docs/planning/BACKLOG.md";
const MARKER: &str =
    "<!-- Generated from docs/planning/backlog.json by cargo xtask plan --write. -->";
const STATUSES: [&str; 6] = [
    "BACKLOG",
    "READY",
    "IN_PROGRESS",
    "BLOCKED",
    "REVIEW",
    "DONE",
];
const PRIORITIES: [&str; 4] = ["P0", "P1", "P2", "P3"];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    version: u8,
    milestones: Vec<Milestone>,
    tasks: Vec<Task>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Milestone {
    id: String,
    title: String,
    exit: String,
}
#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Task {
    id: String,
    title: String,
    description: String,
    objective: String,
    priority: String,
    status: String,
    milestone: String,
    dependencies: Vec<String>,
    domain: String,
    prerequisites: String,
    approach: String,
    files: Vec<String>,
    complexity: String,
    uncertainty: String,
    risks: String,
    performance: String,
    acceptance: String,
    validation: String,
    evidence: String,
    proofs: Vec<String>,
    docs: Vec<String>,
    sections: Vec<u8>,
    features: Vec<String>,
    blocker: Option<String>,
}

fn unique<T: Ord>(values: &[T]) -> bool {
    values.iter().collect::<BTreeSet<_>>().len() == values.len()
}
fn line(text: &str) -> bool {
    !text.trim().is_empty() && !text.contains(['|', '\r', '\n']) && text.trim() == text
}

fn valid_id(id: &str) -> bool {
    id.split_once('-').is_some_and(|(key, n)| {
        (2..=16).contains(&key.len())
            && key.bytes().all(|c| c.is_ascii_uppercase())
            && n.len() == 3
            && n != "000"
            && n.bytes().all(|c| c.is_ascii_digit())
    })
}

fn local_path(name: &str) -> bool {
    line(name)
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b))
        && name.split('/').all(|c| {
            !matches!(
                c,
                "" | "." | ".." | ".git" | "target" | "private" | "userdata"
            )
        })
        && (matches!(
            name.split('/').next(),
            Some("docs" | "crates" | "apps" | "experiments" | "tools" | ".cargo")
        ) || matches!(
            name,
            "Cargo.toml"
                | "Cargo.lock"
                | ".gitignore"
                | ".gitattributes"
                | ".editorconfig"
                | "rust-toolchain.toml"
                | "README.md"
                | "AGENTS.md"
                | "CHANGELOG.md"
                | "ROADMAP.md"
                | "TODO.md"
        ))
}

impl Task {
    fn done(&self) -> bool {
        self.status == "DONE"
    }

    fn validate(&self) -> Result {
        let id = &self.id;
        let fields = [
            &self.title,
            &self.description,
            &self.objective,
            &self.domain,
            &self.prerequisites,
            &self.approach,
            &self.risks,
            &self.performance,
            &self.acceptance,
            &self.validation,
            &self.evidence,
        ];
        if !valid_id(id) || fields.iter().any(|s| !line(s)) {
            return Err(format!("Invalid ID or incomplete text on {id}").into());
        }
        if !PRIORITIES.contains(&self.priority.as_str())
            || !STATUSES.contains(&self.status.as_str())
            || !matches!(self.complexity.as_str(), "S" | "M" | "L" | "XL")
            || !matches!(self.uncertainty.as_str(), "low" | "medium" | "high")
        {
            return Err(format!("Invalid labels on {id}").into());
        }
        if self.files.is_empty()
            || self.docs.is_empty()
            || [
                &self.files,
                &self.docs,
                &self.proofs,
                &self.dependencies,
                &self.features,
            ]
            .iter()
            .any(|xs| !unique(xs))
            || self.sections.is_empty()
            || !unique(&self.sections)
            || self.sections.iter().any(|s| !(1..=38).contains(s))
        {
            return Err(format!("Missing or repeated references on {id}").into());
        }
        if self.done() && self.proofs.is_empty() {
            return Err(format!("{id} has no proof").into());
        }
        if self.blocker.is_some() != (self.status == "BLOCKED")
            || self.blocker.as_deref().is_some_and(|s| !line(s))
        {
            return Err(format!("Invalid blocker on {id}").into());
        }
        for path in self.files.iter().chain(&self.docs).chain(&self.proofs) {
            if !local_path(path) {
                return Err(format!("Non-project reference on {id}").into());
            }
        }
        if self
            .docs
            .iter()
            .chain(&self.proofs)
            .any(|s| !s.ends_with(".md"))
        {
            return Err(format!("Expected Markdown evidence on {id}").into());
        }
        Ok(())
    }
}

impl Plan {
    fn validate(&self) -> Result {
        if self.version != 1 || self.tasks.is_empty() || self.milestones.is_empty() {
            return Err("Missing plan or unsupported version".into());
        }
        for (i, m) in self.milestones.iter().enumerate() {
            if m.id != format!("M{i:02}")
                || !line(&m.title)
                || !line(&m.exit)
                || !self.tasks.iter().any(|t| t.milestone == m.id)
            {
                return Err(format!("Expected a populated milestone M{i:02}").into());
            }
        }
        let mut by_id = BTreeMap::new();
        for (i, t) in self.tasks.iter().enumerate() {
            t.validate()?;
            if !self.milestones.iter().any(|m| m.id == t.milestone)
                || by_id.insert(t.id.as_str(), i).is_some()
            {
                return Err(format!("Duplicate task or unknown milestone on {}", t.id).into());
            }
        }
        let mut indegree = Vec::new();
        let mut users = vec![vec![]; self.tasks.len()];
        for (i, t) in self.tasks.iter().enumerate() {
            indegree.push(t.dependencies.len());
            for dep in &t.dependencies {
                let &j = by_id
                    .get(dep.as_str())
                    .ok_or_else(|| format!("{} needs unknown {dep}", t.id))?;
                let parent = &self.tasks[j];
                if parent.milestone > t.milestone {
                    return Err(format!("{} depends on later milestone via {dep}", t.id).into());
                }
                if !parent.done() && !matches!(t.status.as_str(), "BACKLOG" | "BLOCKED") {
                    return Err(
                        format!("{} cannot be {} until {dep} is DONE", t.id, t.status).into(),
                    );
                }
                users[j].push(i);
            }
        }
        // Kahn's algorithm avoids recursion for deep dependency chains.
        let mut queue: VecDeque<_> = (0..self.tasks.len())
            .filter(|&i| indegree[i] == 0)
            .collect();
        while let Some(i) = queue.pop_front() {
            for &j in &users[i] {
                indegree[j] -= 1;
                if indegree[j] == 0 {
                    queue.push_back(j);
                }
            }
        }
        if let Some(i) = indegree.iter().position(|&n| n > 0) {
            return Err(format!("Cycle affects {}", self.tasks[i].id).into());
        }
        Ok(())
    }

    fn coverage(&self, registry: &[&str]) -> Result {
        let mut features = BTreeSet::new();
        let mut sections = BTreeSet::new();
        let known: BTreeSet<_> = registry.iter().copied().collect();
        for t in &self.tasks {
            for feature in &t.features {
                if !known.contains(feature.as_str()) {
                    return Err(format!("Unknown feature on {}", t.id).into());
                }
                features.insert(feature.as_str());
            }
            sections.extend(t.sections.iter().copied());
        }
        if let Some(missing) = known.difference(&features).next() {
            return Err(format!("Unplanned feature {missing}").into());
        }
        for section in 1..=38 {
            if !sections.contains(&section) {
                return Err(format!("Unplanned section {section}").into());
            }
        }
        Ok(())
    }

    fn files(&self) -> Result {
        let mut checked = BTreeSet::new();
        for t in &self.tasks {
            for path in t.files.iter().chain(&t.docs).chain(&t.proofs) {
                if checked.insert(path) {
                    let p = Path::new(path);
                    if !p.exists() || (path.ends_with(".md") && !p.is_file()) {
                        return Err(
                            format!("Missing reference for {} in {SOURCE}: {path}", t.id).into(),
                        );
                    }
                }
            }
        }
        Ok(())
    }

    fn selected(&self, status: &str) -> Vec<&Task> {
        let mut tasks: Vec<_> = self.tasks.iter().filter(|t| t.status == status).collect();
        tasks.sort_by_key(|t| (&t.priority, &t.milestone));
        tasks
    }
    fn available(&self) -> Vec<&Task> {
        let done: BTreeSet<_> = self
            .tasks
            .iter()
            .filter(|t| t.done())
            .map(|t| &t.id)
            .collect();
        self.selected("BACKLOG")
            .into_iter()
            .filter(|t| t.dependencies.iter().all(|d| done.contains(d)))
            .collect()
    }
    fn counts(&self) -> String {
        let mut out = format!("{} tasks", self.tasks.len());
        for v in PRIORITIES.into_iter().chain(STATUSES) {
            let count = self
                .tasks
                .iter()
                .filter(|t| t.status == v || t.priority == v)
                .count();
            write!(&mut out, " {v}={count}").expect("String writer");
        }
        out
    }

    fn todo(&self) -> Result<String> {
        let mut out = format!(
            "# Travail disponible\n\n{MARKER}\n\nLes tâches sont classées par priorité, jalon puis ordre technique du [registre](docs/planning/backlog.json). `cargo xtask next ID` affiche la fiche. Après toute modification du registre, lancer `cargo xtask plan --write` puis `cargo xtask plan`.\n\n"
        );
        for (status, heading) in [
            ("IN_PROGRESS", "À reprendre"),
            ("REVIEW", "À vérifier"),
            ("READY", "Dix prochaines tâches disponibles"),
            ("BLOCKED", "Blocages explicites"),
        ] {
            let tasks = self.selected(status);
            if tasks.is_empty() {
                continue;
            }
            writeln!(out, "## {heading}\n")?;
            for t in tasks
                .into_iter()
                .take(if status == "READY" { 10 } else { usize::MAX })
            {
                let detail = t.blocker.as_deref().unwrap_or(&t.acceptance);
                writeln!(
                    out,
                    "- **{} · {}** [{}](docs/planning/BACKLOG.md#{}) — {}. {detail}",
                    t.priority,
                    t.milestone,
                    t.id,
                    t.id.to_lowercase(),
                    t.title
                )?;
            }
            out.push('\n');
        }
        let available = self.available();
        if !available.is_empty() {
            writeln!(out, "## Dépendances satisfaites, à préparer\n")?;
            for t in available {
                writeln!(out, "- {} · {} · {}", t.priority, t.id, t.title)?;
            }
            out.push('\n');
        }
        out.push_str("Voir les [jalons](docs/planning/MILESTONES.md), les [dépendances](docs/planning/DEPENDENCIES.md) et les [critères de fin](docs/planning/ACCEPTANCE_CRITERIA.md). Une tâche prête ne garantit ni un parcours de jeu validé, ni la disponibilité immédiate du matériel.\n");
        Ok(out)
    }

    fn backlog(&self) -> Result<String> {
        let mut out = format!(
            "# Registre de travail\n\n{MARKER}\n\nCe document est produit à partir de [backlog.json](backlog.json), source de vérité modifiable. Utiliser `cargo xtask next` pour la sélection et `cargo xtask next ID` pour la fiche complète. Les totaux reflètent un nombre de tâches de tailles différentes. Ils ne mesurent pas la fraction du jeu achevée.\n\n## Répartition\n\n| Priorité | {} | Total |\n|---|---:|---:|---:|---:|---:|---:|---:|\n",
            STATUSES.join(" | ")
        );
        for p in PRIORITIES.into_iter().chain(["Total"]) {
            let subset: Vec<_> = self
                .tasks
                .iter()
                .filter(|t| p == "Total" || t.priority == p)
                .collect();
            write!(out, "| {p} |")?;
            for s in STATUSES {
                write!(
                    out,
                    " {} |",
                    subset.iter().filter(|t| t.status == s).count()
                )?;
            }
            writeln!(out, " {} |", subset.len())?;
        }
        out.push_str("\n## Progression\n\n| Jalon | Terminées | Prêtes | Bloquées explicitement | Total | Sortie attendue |\n|---|---:|---:|---:|---:|---|\n");
        for m in &self.milestones {
            let tasks: Vec<_> = self.tasks.iter().filter(|t| t.milestone == m.id).collect();
            let count = |s| tasks.iter().filter(|t| t.status == s).count();
            writeln!(
                out,
                "| {} · {} | {} | {} | {} | {} | {} |",
                m.id,
                m.title,
                count("DONE"),
                count("READY"),
                count("BLOCKED"),
                tasks.len(),
                m.exit
            )?;
        }
        out.push_str("\n## Traçabilité du cahier des charges\n\nLes exigences sont détaillées dans [REQUIREMENTS](../REQUIREMENTS.md). Les liens couvrent les travaux antérieurs et futurs.\n\n| Section | Tâches |\n|---|---|\n");
        for n in 1..=38 {
            let ids = self
                .tasks
                .iter()
                .filter(|t| t.sections.contains(&n))
                .map(task_link)
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(out, "| §{n} | {ids} |")?;
        }
        out.push_str("\n## Options à raccorder et à vérifier\n\n[Définitions et profils](../architecture/FEATURE_FLAGS.md). La présence d’un réglage dans le moteur de configuration ne clôture pas l’intégration de la fonction.\n\n| Identifiant | Tâches |\n|---|---|\n");
        for d in REGISTRY {
            let ids = self
                .tasks
                .iter()
                .filter(|t| t.features.iter().any(|id| id == d.id))
                .map(task_link)
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(out, "| `{}` | {ids} |", d.id)?;
        }
        for m in &self.milestones {
            writeln!(out, "\n## {} · {}\n", m.id, m.title)?;
            for t in self.tasks.iter().filter(|t| t.milestone == m.id) {
                let deps = t
                    .dependencies
                    .iter()
                    .map(|d| format!("[{d}](#{})", d.to_lowercase()))
                    .collect::<Vec<_>>()
                    .join(", ");
                let deps = if deps.is_empty() { "Aucune" } else { &deps };
                writeln!(
                    out,
                    "### {}\n\n**{} · {} · {}** — {}\n\n{}",
                    t.id, t.priority, t.status, t.domain, t.title, t.description
                )?;
                writeln!(out, "\n- **But.** {}", t.objective)?;
                writeln!(out, "- **Dépendances.** {deps}")?;
                if let Some(b) = &t.blocker {
                    writeln!(out, "- **Blocage.** {b}")?;
                }
                writeln!(out, "- **Prérequis.** {}", t.prerequisites)?;
                writeln!(out, "- **Approche.** {}", t.approach)?;
                writeln!(out, "- **Fichiers connus.** {}", path_links(&t.files))?;
                let uncertainty = match t.uncertainty.as_str() {
                    "high" => "forte",
                    "medium" => "moyenne",
                    _ => "faible",
                };
                writeln!(
                    out,
                    "- **Complexité {} et incertitude {}.** {}",
                    t.complexity, uncertainty, t.risks
                )?;
                writeln!(out, "- **Performance.** {}", t.performance)?;
                writeln!(out, "- **Critère.** {}", t.acceptance)?;
                writeln!(out, "- **Contrôle.** {}", t.validation)?;
                writeln!(out, "- **Preuve attendue.** {}", t.evidence)?;
                if !t.proofs.is_empty() {
                    writeln!(
                        out,
                        "- **Résultats disponibles.** {}",
                        path_links(&t.proofs)
                    )?;
                }
                writeln!(
                    out,
                    "- **Documentation à tenir à jour.** {}\n",
                    path_links(&t.docs)
                )?;
            }
            out.pop();
        }
        Ok(out)
    }
}

fn task_link(t: &Task) -> String {
    format!("[{}](#{})", t.id, t.id.to_lowercase())
}

fn path_links(paths: &[String]) -> String {
    paths
        .iter()
        .map(|s| format!("[{s}](../../{s})"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn load() -> Result<Plan> {
    let p: Plan = serde_json::from_slice(&fs::read(SOURCE)?)?;
    p.validate()?;
    p.coverage(&REGISTRY.iter().map(|d| d.id).collect::<Vec<_>>())?;
    Ok(p)
}

fn needs_update(path: &str, data: &str, write: bool) -> Result<bool> {
    let existing = match fs::symlink_metadata(path) {
        Ok(info) if info.is_file() => Some(fs::read_to_string(path)?.replace("\r\n", "\n")),
        Ok(_) => return Err(format!("Invalid output {path}").into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.into()),
    };
    if existing.as_deref() == Some(data) {
        return Ok(false);
    }
    if !write {
        return Err(format!("Outdated {path}. Run cargo xtask plan --write").into());
    }
    if existing.is_some_and(|s| !s.lines().take(4).any(|line| line == MARKER)) {
        return Err(format!("Refusing to overwrite an unmanaged file at {path}").into());
    }
    Ok(true)
}

pub(super) fn check(write: bool) -> Result {
    let plan = load()?;
    plan.files()?;
    // Validate both destinations before making any change. Never replace a
    // manually maintained view when the other view needs to be refreshed.
    let todo = plan.todo()?;
    let backlog = plan.backlog()?;
    let update_todo = needs_update(TODO, &todo, write)?;
    let update_backlog = needs_update(BACKLOG, &backlog, write)?;
    if update_todo {
        fs::write(TODO, todo)?;
    }
    if update_backlog {
        fs::write(BACKLOG, backlog)?;
    }
    println!(
        "{} milestones, {}, {} ready to refine",
        plan.milestones.len(),
        plan.counts(),
        plan.available().len()
    );
    Ok(())
}

pub(super) fn next(id: Option<&str>) -> Result {
    let plan = load()?;
    if let Some(id) = id {
        let task = plan
            .tasks
            .iter()
            .find(|t| t.id == id)
            .ok_or("Unknown task ID")?;
        let text = plan.backlog()?;
        let header = format!("### {}\n", task.id);
        let section = text.split_once(&header).ok_or("Missing task")?.1;
        println!(
            "{} · {}\n{}",
            task.id,
            task.milestone,
            section.split("\n##").next().unwrap_or_default().trim()
        );
        return Ok(());
    }
    println!("{}", plan.counts());
    for state in ["IN_PROGRESS", "REVIEW", "READY", "BLOCKED"] {
        for t in
            plan.selected(state)
                .into_iter()
                .take(if state == "READY" { 10 } else { usize::MAX })
        {
            println!(
                "{} {} {} {} · {}",
                state, t.id, t.priority, t.milestone, t.title
            );
            if let Some(b) = &t.blocker {
                println!("  {b}")
            }
        }
    }
    for t in plan.available() {
        println!("Available for refinement {} · {}", t.id, t.title)
    }
    Ok(())
}
