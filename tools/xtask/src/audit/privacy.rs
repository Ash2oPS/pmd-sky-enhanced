//! Conservative text-source policy for this repository. Pattern matches signal
//! review, never proof that a credential is live. This is not a history scan.
pub(super) fn source_name(path: &str) -> bool {
    if path
        .chars()
        .any(|c| c.is_control() || matches!(c, ':' | '\\'))
    {
        return false;
    }
    let lower = path.to_ascii_lowercase();
    if secret(path, &lower) {
        return false;
    }
    for piece in lower.split('/') {
        if matches!(
            piece,
            "" | "."
                | ".."
                | ".git"
                | "target"
                | "generated"
                | "build"
                | "private"
                | "userdata"
                | "roms"
                | "references"
                | "extracted"
                | "saves"
                | "backups"
                | "captures"
                | "traces"
                | "logs"
                | "node_modules"
                | ".idea"
                | ".vscode"
        ) || piece.ends_with([' ', '.'])
            || piece.starts_with(".env")
            || piece.contains(".local.")
        {
            return false;
        }
    }
    if matches!(
        lower.as_str(),
        ".gitignore" | ".gitattributes" | ".editorconfig" | "cargo.lock" | "license"
    ) {
        return true;
    }
    let Some((stem, ext)) = lower.rsplit_once('.') else {
        return false;
    };
    let stem = stem.rsplit('/').next().unwrap_or_default();
    if stem.is_empty()
        || matches!(stem, "credentials" | "secrets" | "id_rsa" | "id_ed25519")
        || matches!(ext, "json" | "xml" | "toml" | "yaml" | "yml")
            && stem.split(['-', '_', '.']).any(|s| {
                matches!(
                    s,
                    "trace"
                        | "traces"
                        | "crash"
                        | "dump"
                        | "logs"
                        | "capture"
                        | "perfetto"
                        | "userdata"
                        | "keystore"
                )
            })
        || stem.rsplit_once('.').is_some_and(|(_, ext)| {
            matches!(
                ext,
                "sav" | "srm" | "dsv" | "nds" | "trace" | "log" | "pem" | "key" | "apk" | "bin"
            )
        })
    {
        return false;
    }
    matches!(
        ext,
        "rs" | "md"
            | "toml"
            | "json"
            | "yaml"
            | "yml"
            | "ps1"
            | "sh"
            | "xml"
            | "java"
            | "kt"
            | "kts"
            | "c"
            | "h"
            | "cpp"
            | "hpp"
            | "wgsl"
    )
}

fn private_path(line: &str) -> bool {
    let line = line.replace('\\', "/");
    let bytes = line.as_bytes();
    line.match_indices(":/").any(|(i, _)| {
        i > 0
            && bytes[i - 1].is_ascii_alphabetic()
            && (i < 2 || !bytes[i - 2].is_ascii_alphanumeric())
            && {
                let path = line[i + 2..].trim_start_matches('/');
                let root = path.split('/').next().unwrap_or_default();
                [
                    "users",
                    "documents and settings",
                    "onedrive",
                    "desktop",
                    "downloads",
                    "documents",
                    "appdata",
                    "profiles",
                    "private",
                ]
                .contains(&root)
                    || path
                        .split(['"', '\'', ' ', '\t'])
                        .next()
                        .is_some_and(|s| s.contains('/'))
            }
    })
}

fn secret(line: &str, lower: &str) -> bool {
    if lower.split_once("-----begin ").is_some_and(|(_, tail)| {
        tail.starts_with("private key-----")
            || tail
                .split_once(" private key-----")
                .is_some_and(|(algorithm, _)| {
                    algorithm
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == ' ')
                })
    }) {
        return true;
    }
    for word in line.split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '_' | '-')) {
        if word.len() >= 20
            && [
                "ghp_",
                "gho_",
                "ghu_",
                "ghs_",
                "ghr_",
                "github_pat_",
                "glpat-",
                "sk-",
                "xoxb-",
                "xoxp-",
                "AKIA",
                "ASIA",
                "AIza",
                "npm_",
                "pypi-",
            ]
            .iter()
            .any(|prefix| word.starts_with(prefix))
        {
            return true;
        }
    }
    if lower.split("://").skip(1).any(|s| {
        let auth = s
            .split(['/', '?', '#', ' ', '"', '\''])
            .next()
            .unwrap_or_default();
        auth.split_once('@')
            .is_some_and(|(login, _)| login.contains(':'))
    }) {
        return true;
    }
    for key in [
        "api_key",
        "api-key",
        "apikey",
        "access_token",
        "api_token",
        "auth_token",
        "client_secret",
        "private_key",
        "secret_access_key",
        "secret_key",
        "password",
        "passwd",
        "storepassword",
        "keypassword",
        "authorization",
    ] {
        for tail in lower.split(key).skip(1) {
            let tail = tail.trim_start_matches(['"', '\'', ' ', '\t']);
            if let Some(value) = tail.strip_prefix([':', '=']) {
                let value = value.trim_start_matches(['"', '\'', ' ', '\t']);
                if !value.starts_with(['$', '<', '{', '%'])
                    && value
                        .split(['"', '\'', ' ', '\t', ',', ';'])
                        .next()
                        .is_some_and(|s| s.len() >= 8)
                {
                    return true;
                }
                if value.starts_with("bearer ") && value.len() > 15 {
                    return true;
                }
            }
        }
    }
    false
}

pub(super) fn inspect(bytes: &[u8]) -> Result<&str, String> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| "binary or non-UTF-8 content".to_string())?
        .trim_start_matches('\u{feff}');
    if text
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\r' | '\n' | '\t'))
    {
        return Err("binary or disallowed control byte".into());
    }
    for (i, line) in text.lines().enumerate() {
        let lower = line.to_ascii_lowercase();
        let reason = if private_path(&lower) {
            "private absolute path"
        } else if secret(line, &lower) {
            "possible credential"
        } else if lower
            .split_once("\"traceevents\"")
            .is_some_and(|(_, tail)| tail.trim_start().starts_with(':'))
            || lower.trim_start().starts_with("# tracer: nop")
        {
            "raw trace signature"
        } else {
            continue;
        };
        return Err(format!("line {} - {reason}", i + 1));
    }
    Ok(text)
}
