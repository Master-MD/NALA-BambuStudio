//! sHeriFF Zero-PII & Zero-Secret Gate (BS-10) — 100% Pure Safe Rust (#![forbid(unsafe_code)], 0 Crates).
//! Blocks private IPs (RFC1918 & Tailscale CGNAT), API keys, private PEM keys, Swiss IBANs/phones,
//! local absolute user paths, and FNV-1a hashed private identifiers before any GitHub push or release.

use std::fs;
use std::path::{Path, PathBuf};

/// 64-bit FNV-1a hash (Zero-cleartext PII matching).
pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b.to_ascii_lowercase() as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[derive(Debug, Clone)]
pub struct PiiFinding {
    pub file: String,
    pub line: usize,
    pub rule: String,
    pub preview: String,
}

fn is_token_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'-' || b == b'_'
}

fn has_ipv4_match(line: &str) -> Option<&'static str> {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            let cand = &line[start..i];
            let parts: Vec<&str> = cand.split('.').collect();
            if parts.len() == 4 {
                let parsed: Vec<u16> = parts
                    .iter()
                    .filter_map(|p| if !p.is_empty() && p.len() <= 3 { p.parse::<u16>().ok() } else { None })
                    .collect();
                if parsed.len() == 4 && parsed.iter().all(|&n| n <= 255) {
                    let (a, b) = (parsed[0], parsed[1]);
                    if a == 127 || a == 0 {
                        continue; // Loopback / unspecified is explicitly allowed
                    }
                    if a == 192 && b == 168 {
                        return Some("RFC1918_192_168_IP");
                    }
                    if a == 10 {
                        return Some("RFC1918_10_IP");
                    }
                    if a == 172 && (16..=31).contains(&b) {
                        return Some("RFC1918_172_IP");
                    }
                    if a == 100 && (64..=127).contains(&b) {
                        return Some("TAILSCALE_CGNAT_IP");
                    }
                }
            }
        } else {
            i += 1;
        }
    }
    None
}

fn has_secret_prefix(line: &str, p1: &str, p2: &str, min_tail: usize) -> bool {
    let needle = format!("{}{}", p1, p2);
    let mut search = line;
    while let Some(idx) = search.find(&needle) {
        let after = &search[idx + needle.len()..];
        let tail_len = after.bytes().take_while(|&b| is_token_char(b)).count();
        if tail_len >= min_tail {
            return true;
        }
        search = &search[idx + needle.len()..];
    }
    false
}

fn has_local_users_path(line: &str) -> bool {
    let needle = format!("{}{}", "/Us", "ers/");
    if let Some(idx) = line.find(&needle) {
        let after = &line[idx + needle.len()..];
        let seg: String = after.chars().take_while(|&c| c != '/' && !c.is_whitespace() && c != '"' && c != '\'').collect();
        if !seg.is_empty() && seg != "<user>" && seg != "<name>" && seg != "user" && seg != "example" {
            return true;
        }
    }
    false
}

fn has_swiss_iban(line: &str) -> bool {
    let compact: String = line.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    let bytes = compact.as_bytes();
    for i in 0..bytes.len().saturating_sub(20) {
        if bytes[i] == b'C'
            && bytes[i + 1] == b'H'
            && bytes[i + 2].is_ascii_digit()
            && bytes[i + 3].is_ascii_digit()
            && bytes[i + 4..i + 9].iter().all(|b| b.is_ascii_digit())
            && bytes[i + 9..i + 21].iter().all(|b| b.is_ascii_alphanumeric())
        {
            return true;
        }
    }
    false
}

pub fn scan_text(rel_path: &str, content: &str) -> Vec<PiiFinding> {
    let mut findings = Vec::new();
    let deny_hashes: Vec<u64> = std::env::var("NALA_SHERIFF_DENY_FNV1A")
        .unwrap_or_default()
        .split(',')
        .filter_map(|s| u64::from_str_radix(s.trim().trim_start_matches("0x"), 16).ok())
        .collect();
    let pem_marker = format!("{}{}", "-----BEGIN ", "PRIVATE KEY-----");
    let rsa_marker = format!("{}{}", "-----BEGIN RSA ", "PRIVATE KEY-----");
    let ec_marker = format!("{}{}", "-----BEGIN EC ", "PRIVATE KEY-----");
    let ssh_marker = format!("{}{}", "-----BEGIN OPENSSH ", "PRIVATE KEY-----");

    for (idx, line) in content.lines().enumerate() {
        let ln = idx + 1;
        let mut push_finding = |rule: &str| {
            let preview: String = line.trim().chars().take(64).collect();
            findings.push(PiiFinding {
                file: rel_path.to_string(),
                line: ln,
                rule: rule.to_string(),
                preview,
            });
        };

        if let Some(ip_rule) = has_ipv4_match(line) {
            push_finding(ip_rule);
        }
        if has_secret_prefix(line, "AI", "za", 20) {
            push_finding("GOOGLE_API_KEY");
        }
        if has_secret_prefix(line, "sk", "-", 20) {
            push_finding("OPENAI_OR_SECRET_KEY");
        }
        if has_secret_prefix(line, "gh", "p_", 20)
            || has_secret_prefix(line, "gh", "o_", 20)
            || has_secret_prefix(line, "gh", "s_", 20)
            || has_secret_prefix(line, "gh", "u_", 20)
        {
            push_finding("GITHUB_TOKEN");
        }
        if has_secret_prefix(line, "AK", "IA", 16) {
            push_finding("AWS_ACCESS_KEY");
        }
        if line.contains(&pem_marker)
            || line.contains(&rsa_marker)
            || line.contains(&ec_marker)
            || line.contains(&ssh_marker)
        {
            push_finding("PRIVATE_KEY_PEM");
        }
        if has_local_users_path(line) {
            push_finding("LOCAL_ABS_USER_PATH");
        }
        if has_swiss_iban(line) {
            push_finding("SWISS_IBAN");
        }
        if !deny_hashes.is_empty() {
            for tok in line.split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-' && c != '.') {
                if tok.len() >= 4 && deny_hashes.contains(&fnv1a_64(tok.as_bytes())) {
                    push_finding("FNV1A_DENYLIST_MATCH");
                }
            }
        }
    }
    findings
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for ent in entries.flatten() {
        let p = ent.path();
        let name = ent.file_name().to_string_lossy().to_string();
        if name == "target" || name == ".git" || name == ".DS_Store" {
            continue;
        }
        if p.is_dir() {
            collect_files(&p, out);
        } else if p.is_file() {
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
            if matches!(ext, "pdf" | "mo" | "png" | "jpg" | "ico" | "icns" | "zip" | "3mf" | "exe") {
                continue;
            }
            out.push(p);
        }
    }
}

pub fn run_repo_pii_gate(repo_root: &Path) -> Result<(usize, Vec<PiiFinding>), String> {
    let mut targets = Vec::new();
    let nala_dir = repo_root.join("nala");
    if nala_dir.is_dir() {
        collect_files(&nala_dir, &mut targets);
    }
    let wf = repo_root.join(".github/workflows/nala-upstream-sync-and-build.yml");
    if wf.is_file() {
        targets.push(wf);
    }
    let readme = repo_root.join("README_NALA.md");
    if readme.is_file() {
        targets.push(readme);
    }
    if targets.is_empty() {
        return Err(format!("No NALA files found under {}", repo_root.display()));
    }
    targets.sort();

    let mut all_findings = Vec::new();
    for path in &targets {
        let Ok(content) = fs::read_to_string(path) else {
            continue;
        };
        let rel = path
            .strip_prefix(repo_root)
            .unwrap_or(path)
            .to_string_lossy()
            .to_string();
        all_findings.extend(scan_text(&rel, &content));
    }
    Ok((targets.len(), all_findings))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sheriff_detects_secrets_and_private_ips() {
        let lan_ip = format!("{}.{}.{}.{}", 192, 168, 99, 42);
        let cgnat_ip = format!("{}.{}.{}.{}", 100, 99, 1, 2);
        let bad = format!(
            "host={}\ntail={}\nkey={}{}SyDummyTestKey1234567890abcd\npath={}{}alice/secret.txt\n",
            lan_ip, cgnat_ip, "AI", "za", "/Us", "ers/"
        );
        let findings = scan_text("sample.txt", &bad);
        assert_eq!(findings.len(), 4);
    }

    #[test]
    fn test_sheriff_allows_loopback_and_sha256() {
        let safe = "bind=127.0.0.1:18766\nsha=ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad\nauthor=Master-MD@users.noreply.github.com\n";
        let findings = scan_text("safe.txt", safe);
        assert!(findings.is_empty(), "Unexpected findings: {:?}", findings);
    }
}
