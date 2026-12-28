//! Pure Safe Rust .3mf (ZIP) Security & Metadata Inspector (BS-11).
//! Zero external crates, #![forbid(unsafe_code)].
//! Enforces sHeriFF SEC-03 (Path-Traversal Blockade) and ZIP-Bomb Defense before slicing foreign 3MFs.

use std::fs;
use std::path::Path;

use crate::filamentrix_ipc::json_escape;
use crate::sha256::sha256_hex;

const ZIP_LOCAL_HEADER_SIG: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];
const ZIP_CENTRAL_HEADER_SIG: [u8; 4] = [0x50, 0x4b, 0x01, 0x02];
const MAX_SAFE_UNCOMPRESSED_BYTES: u64 = 512 * 1024 * 1024; // 512 MB cap
const MAX_SAFE_RATIO: u64 = 120;

#[derive(Debug, Clone)]
pub struct ThreeMfReport {
    pub ok: bool,
    pub sha256: String,
    pub file_bytes: usize,
    pub entries: usize,
    pub model_files: usize,
    pub plate_gcodes: usize,
    pub thumbnails: usize,
    pub total_compressed: u64,
    pub total_uncompressed: u64,
    pub security_vetoes: Vec<String>,
}

fn read_u16_le(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}

fn read_u32_le(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

fn is_unsafe_entry_name(name: &str) -> bool {
    name.starts_with('/')
        || name.starts_with('\\')
        || name.contains("..")
        || name.contains('\0')
        || (name.len() >= 2 && name.as_bytes()[1] == b':')
}

pub fn inspect_3mf_bytes(data: &[u8]) -> Result<ThreeMfReport, String> {
    if data.len() < 30 || data[0..4] != ZIP_LOCAL_HEADER_SIG {
        return Err("Not a valid .3mf / ZIP archive (missing PK local header)".to_string());
    }
    let digest = sha256_hex(data);
    let mut entries = 0usize;
    let mut model_files = 0usize;
    let mut plate_gcodes = 0usize;
    let mut thumbnails = 0usize;
    let mut total_compressed = 0u64;
    let mut total_uncompressed = 0u64;
    let mut vetoes = Vec::new();

    // Scan Central Directory entries (authoritative sizes & names even when data descriptor bit is set)
    let mut pos = 0usize;
    let mut found_cd = false;
    while pos + 46 <= data.len() {
        if data[pos..pos + 4] == ZIP_CENTRAL_HEADER_SIG {
            found_cd = true;
            let comp_size = read_u32_le(data, pos + 20) as u64;
            let uncomp_size = read_u32_le(data, pos + 24) as u64;
            let name_len = read_u16_le(data, pos + 28) as usize;
            let extra_len = read_u16_le(data, pos + 30) as usize;
            let comment_len = read_u16_le(data, pos + 32) as usize;
            let name_start = pos + 46;
            let name_end = name_start.saturating_add(name_len);
            if name_end > data.len() {
                vetoes.push("TRUNCATED_CENTRAL_DIRECTORY".to_string());
                break;
            }
            let name = String::from_utf8_lossy(&data[name_start..name_end]).to_string();
            entries += 1;
            total_compressed = total_compressed.saturating_add(comp_size);
            total_uncompressed = total_uncompressed.saturating_add(uncomp_size);

            if is_unsafe_entry_name(&name) {
                vetoes.push(format!("SEC-03_PATH_TRAVERSAL:{}", name));
            }
            if comp_size > 0 && uncomp_size > 32 * 1024 * 1024 && (uncomp_size / comp_size) > MAX_SAFE_RATIO {
                vetoes.push(format!("ZIP_BOMB_RATIO_VETO:{}", name));
            }

            let lower = name.to_lowercase();
            if lower.ends_with(".model") {
                model_files += 1;
            } else if lower.ends_with(".gcode") {
                plate_gcodes += 1;
            } else if lower.ends_with(".png") {
                thumbnails += 1;
            }

            pos = name_end.saturating_add(extra_len).saturating_add(comment_len);
        } else {
            pos += 1;
        }
    }

    if !found_cd {
        vetoes.push("MISSING_ZIP_CENTRAL_DIRECTORY".to_string());
    }
    if total_uncompressed > MAX_SAFE_UNCOMPRESSED_BYTES {
        vetoes.push(format!("ZIP_BOMB_TOTAL_SIZE_VETO:{}", total_uncompressed));
    }

    Ok(ThreeMfReport {
        ok: vetoes.is_empty(),
        sha256: digest,
        file_bytes: data.len(),
        entries,
        model_files,
        plate_gcodes,
        thumbnails,
        total_compressed,
        total_uncompressed,
        security_vetoes: vetoes,
    })
}

pub fn inspect_3mf_file(path: &Path) -> Result<ThreeMfReport, String> {
    let data = fs::read(path).map_err(|e| format!("Cannot read {}: {}", path.display(), e))?;
    inspect_3mf_bytes(&data)
}

pub fn report_to_json(r: &ThreeMfReport) -> String {
    let veto_arr: Vec<String> = r
        .security_vetoes
        .iter()
        .map(|v| format!("\"{}\"", json_escape(v)))
        .collect();
    format!(
        r#"{{"ok":{},"sha256":"{}","file_bytes":{},"entries":{},"model_files":{},"plate_gcodes":{},"thumbnails":{},"total_compressed":{},"total_uncompressed":{},"security_vetoes":[{}]}}"#,
        r.ok,
        r.sha256,
        r.file_bytes,
        r.entries,
        r.model_files,
        r.plate_gcodes,
        r.thumbnails,
        r.total_compressed,
        r.total_uncompressed,
        veto_arr.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_minimal_zip(entry_name: &str) -> Vec<u8> {
        let mut z = Vec::new();
        // Local file header
        z.extend_from_slice(&ZIP_LOCAL_HEADER_SIG);
        z.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        z.extend_from_slice(&0u32.to_le_bytes()); // comp
        z.extend_from_slice(&0u32.to_le_bytes()); // uncomp
        z.extend_from_slice(&(entry_name.len() as u16).to_le_bytes());
        z.extend_from_slice(&0u16.to_le_bytes());
        z.extend_from_slice(entry_name.as_bytes());
        // Central directory header
        z.extend_from_slice(&ZIP_CENTRAL_HEADER_SIG);
        z.extend_from_slice(&[20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        z.extend_from_slice(&0u32.to_le_bytes()); // comp
        z.extend_from_slice(&0u32.to_le_bytes()); // uncomp
        z.extend_from_slice(&(entry_name.len() as u16).to_le_bytes());
        z.extend_from_slice(&0u16.to_le_bytes());
        z.extend_from_slice(&0u16.to_le_bytes());
        z.extend_from_slice(&[0u8; 12]);
        z.extend_from_slice(entry_name.as_bytes());
        z
    }

    #[test]
    fn test_3mf_blocks_path_traversal() {
        let bad = make_minimal_zip("../../etc/passwd");
        let rep = inspect_3mf_bytes(&bad).unwrap();
        assert!(!rep.ok);
        assert!(rep.security_vetoes.iter().any(|v| v.contains("SEC-03_PATH_TRAVERSAL")));
    }

    #[test]
    fn test_3mf_accepts_clean_model() {
        let good = make_minimal_zip("3D/3dmodel.model");
        let rep = inspect_3mf_bytes(&good).unwrap();
        assert!(rep.ok);
        assert_eq!(rep.model_files, 1);
    }
}
