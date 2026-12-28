# NALA-BambuStudio — `v02.09.02.65-nala.2` (Phase 1 + Phase 1.5 Security & Upstream Upgrade)

> **Fork von:** [`bambulab/BambuStudio`](https://github.com/bambulab/BambuStudio) (**`v02.09.02.65`** Public Release + Dec 2026 Community Fixes, **AGPLv3**)  
> **Standard:** `TheStandart` · `NCSP v2.5` · `sHeriFF` Zero-PII & `.3mf` ZIP-Guard · `100 %` Bambu-Drucker-Parität (`A1`, `P1`, `X1`, `H2D`, `H3C`, `AMS`)

---

## Was `v02.09.02.65-nala.2` liefert (`0 %` Feature-Verlust, `0` Upstream-Merge-Konflikte, `0` PII)

| Paket | Modul | Beschreibung |
| :--- | :--- | :--- |
| **`BS-01` + `BS-09`** | **Dual-Source Upstream Auto-Sync & Multi-OS CI** | [`.github/workflows/nala-upstream-sync-and-build.yml`](.github/workflows/nala-upstream-sync-and-build.yml) + [`nala/scripts/nala_patch_queue.sh`](nala/scripts/nala_patch_queue.sh) überwachen täglich **sowohl `upstream/master` als auch das neueste offizielle `bambulab/BambuStudio` Release-Tag (`v02.09.02.65`)**, halten `master` konfliktfrei synchron, wenden die 4 C++-Patches auf `nala-optimized` an und publizieren SHA-256-verifizierte Multi-OS-Releases. |
| **`BS-02`** | **Ubuntu Intel-GPU & Startup Turbo** | [`nala/patches/0001-bs02-ubuntu-intel-gpu-webkit-and-startup-turbo.patch`](nala/patches/0001-bs02-ubuntu-intel-gpu-webkit-and-startup-turbo.patch) + [`nala/scripts/nala-bambu-studio-ubuntu.sh`](nala/scripts/nala-bambu-studio-ubuntu.sh): Intel-Mesa-Guard (`0x8086`), `WEBKIT_DISABLE_DMABUF_RENDERER=1` vor `wxEntry()`, Intel-MSAA `X4` & `4096px` Textur-Cap, `mimalloc`/`jemalloc`. |
| **`BS-03`** | **Merge-Safe `sHeriFF` Skin-Engine (5 Skins)** | [`nala/patches/0002-bs03-merge-safe-sheriff-skin-engine.patch`](nala/patches/0002-bs03-merge-safe-sheriff-skin-engine.patch) + [`nala/skins/`](nala/skins/): `StateColor.cpp` Runtime-Hook + `WebView.cpp` CSS-Injection (0 Edits an 299 `#00AE42`-Stellen!). 5 FIPS-180-4 SHA-256 Skins. |
| **`BS-04`** | **`sHeriFF` Dual-Mode Privacy & Security Guard** | [`nala/patches/0003-bs04-sheriff-dual-mode-privacy-and-plugin-guard.patch`](nala/patches/0003-bs04-sheriff-dual-mode-privacy-and-plugin-guard.patch): `NALA_NETWORK_MODE=compat` (100 % Cloud/Bambu Connect/H2D/H3C + in-process SHA-256 Plugin-Pin) ↔ `NALA_NETWORK_MODE=lan_only` (0 % Cloud-OSS, 0 % Telemetrie). |
| **`BS-05`** | **5-Sprachen-Suite (`DE/FR/IT/RM/EN`) + Offline-PDFs** | [`nala/patches/0004-bs05-romansh-5lang-i18n.patch`](nala/patches/0004-bs05-romansh-5lang-i18n.patch) + [`resources/i18n/rm/BambuStudio.mo`](resources/i18n/rm/BambuStudio.mo) + 5 Offline-PDFs [`nala/docs/pdf/`](nala/docs/pdf/) + [`nala/docs/CAVEMAN_GUIDE_5LANG.md`](nala/docs/CAVEMAN_GUIDE_5LANG.md). |
| **`BS-06` + `BS-10` + `BS-11`** | **Pure Safe Rust Bridge `v1.1.0` + `sHeriFF` Zero-PII & `.3mf` Guard** | [`nala/rust/nala-bambu-bridge-rs/`](nala/rust/nala-bambu-bridge-rs/) (`#![forbid(unsafe_code)]`, 0 Crates, 0 % Python): Localhost-Only IPC (`127.0.0.1:18766` → `NALA Filamentrix :18765`), harter `--sheriff-pii-gate` Blocker (0 IPs, 0 API-Keys, 0 private Pfade), `--inspect-3mf` Path-Traversal/ZIP-Bomb-Schutz & 5-Sprachen-PDF-Engine. |

---

## Schnellstart

```bash
# 1. NALA Bridge bauen, 5 Skins & 5 PDFs + Patch-Queue verifizieren:
bash nala/scripts/nala_build_local.sh --bridge-only

# 2. Vollen optimierten Slicer bauen (Ubuntu oder macOS):
bash nala/scripts/nala_build_local.sh --full-slicer

# 3. Unter Ubuntu mit Intel-GPU-Turbo & Porsche v4 / NALA Obsidian Skin starten:
NALA_SKIN=nala-obsidian NALA_NETWORK_MODE=compat bash nala/scripts/nala-bambu-studio-ubuntu.sh

# 4. Pure-Rust Bridge zu NALA Filamentrix (:18765) starten:
./nala/rust/nala-bambu-bridge-rs/target/release/nala-bambu-bridge-rs --serve 18766 18765
```

## Lizenz & AGPLv3-Isolation
`NALA-BambuStudio` und alle Patches unter `nala/patches/` sowie `nala-bambu-bridge-rs` stehen sauber unter **GNU AGPLv3** (entsprechend Upstream `bambulab/BambuStudio`). Die Kommunikation mit `NALA Filamentrix` erfolgt ausschliesslich über lokale Prozess-/IPC-Grenzen (`127.0.0.1:18766` / Headless `--slice` / `.3mf`).
