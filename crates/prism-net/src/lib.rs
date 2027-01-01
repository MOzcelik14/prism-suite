// Copyright (C) 2026 Murat Özçelik <mozcelik14>
// SPDX-License-Identifier: GPL-3.0-only

pub mod cache;
pub mod github;
pub mod verify;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use ed25519_dalek::VerifyingKey;
use prism_core::catalog::{AppEntry, AppId};
use prism_core::error::PrismError;
use prism_core::manifest::{TargetArch, TargetOs};
use prism_core::state::{ReleaseChannel, ReleaseInfo};
use sha2::{Digest, Sha256};
use thiserror::Error;

pub use cache::ReleaseCache;
pub use github::{
    extract_changelog_section, find_newest_compatible_release,
    find_newest_compatible_release_for_name, needs_changelog_fetch, parse_compare_url,
    parse_version, GitHubAsset, GitHubRelease,
};
pub use verify::{parse_signature_bytes, verify_ed25519_signature, verify_sha256sums};

/// Compile-time configurable Ed25519 public key for release signature verification.
/// In production, set `PRISM_PUBLIC_KEY=<hex-or-base64>` at build time.
pub const DEFAULT_ED25519_PUBLIC_KEY_HEX: &str = match option_env!("PRISM_PUBLIC_KEY") {
    Some(val) => val,
    None => "0000000000000000000000000000000000000000000000000000000000000000",
};

#[derive(Debug, Error)]
pub enum NetError {
    #[error("Operation cancelled by user")]
    Cancelled,

    #[error("GitHub API rate limit exceeded. Please try again later.")]
    RateLimited,

    #[error("Network connection offline or unreachable: {0}")]
    Offline(String),

    #[error("HTTP request error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Checksum mismatch: expected {expected}, calculated {actual}")]
    ChecksumMismatch { expected: String, actual: String },

    #[error("Cryptographic signature verification failed: {0}")]
    SignatureInvalid(String),

    #[error("Invalid public key format: {0}")]
    InvalidPublicKey(String),
}

impl From<NetError> for PrismError {
    fn from(err: NetError) -> Self {
        match err {
            NetError::Cancelled => PrismError::Network("Download cancelled".to_string()),
            NetError::RateLimited => {
                PrismError::Network("GitHub API rate limit exceeded".to_string())
            }
            NetError::Offline(msg) => PrismError::Network(format!("Offline: {}", msg)),
            NetError::Http(e) => PrismError::Network(e.to_string()),
            NetError::ChecksumMismatch { .. } | NetError::SignatureInvalid(_) => {
                PrismError::Security(err.to_string())
            }
            NetError::InvalidPublicKey(msg) => PrismError::Security(msg),
        }
    }
}

/// Helper function to parse hex string into bytes without external hex crate.
pub fn parse_hex(hex_str: &str) -> Result<Vec<u8>, NetError> {
    let clean = hex_str.trim();
    if !clean.len().is_multiple_of(2) {
        return Err(NetError::InvalidPublicKey(
            "Hex string length must be even".to_string(),
        ));
    }
    (0..clean.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&clean[i..i + 2], 16)
                .map_err(|e| NetError::InvalidPublicKey(format!("Invalid hex character: {}", e)))
        })
        .collect()
}

/// Maximum allowed download size for a single release archive (2 GiB).
pub const MAX_DOWNLOAD_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// Maximum allowed size for text manifests (SHA256SUMS, signatures) (16 MiB).
pub const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;

/// Validates that a URL uses HTTPS before making a network request.
pub fn validate_https_url(url: &str) -> Result<(), NetError> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") {
        return Err(NetError::Offline(format!(
            "Refusing non-HTTPS URL: {}",
            trimmed
        )));
    }
    Ok(())
}

/// Formats an error together with its causal source chain for actionable diagnostics.
fn format_error_chain(err: &dyn std::error::Error) -> String {
    let mut msg = err.to_string();
    let mut source = err.source();
    while let Some(s) = source {
        let s_str = s.to_string();
        if !msg.contains(&s_str) {
            msg.push_str(": ");
            msg.push_str(&s_str);
        }
        source = s.source();
    }
    msg
}

/// Maximum number of retry attempts for interrupted downloads.
const DOWNLOAD_MAX_RETRIES: u32 = 3;

/// Network client for fetching releases and update manifests.
#[derive(Clone)]
pub struct NetworkClient {
    client: reqwest::Client,
}

impl NetworkClient {
    pub fn new() -> Result<Self, NetError> {
        let client = reqwest::Client::builder()
            .https_only(true)
            .connect_timeout(Duration::from_secs(20))
            .read_timeout(Duration::from_secs(60))
            .redirect(reqwest::redirect::Policy::limited(10))
            .user_agent(concat!(
                "prisM-Suite/",
                env!("CARGO_PKG_VERSION"),
                " (desktop)"
            ))
            .build()?;
        Ok(Self { client })
    }

    pub fn client(&self) -> &reqwest::Client {
        &self.client
    }

    /// Fetches all GitHub releases for a given repository with caching using an arbitrary cache key.
    pub async fn fetch_repo_releases(
        &self,
        cache_key: &str,
        repository_url: &str,
        force_refresh: bool,
    ) -> Result<Vec<GitHubRelease>, NetError> {
        // Check cache first (15-minute default TTL = 900 seconds)
        if !force_refresh {
            if let Some(cached) = ReleaseCache::get_by_key(cache_key, 900) {
                return Ok(cached);
            }
        }

        let (owner, repo) = extract_owner_and_repo(repository_url).ok_or_else(|| {
            NetError::Offline(format!("Invalid repository URL: {}", repository_url))
        })?;

        let api_url = format!("https://api.github.com/repos/{}/{}/releases", owner, repo);

        let response = match self
            .client
            .get(&api_url)
            .timeout(Duration::from_secs(30))
            .header("Accept", "application/vnd.github.v3+json")
            .send()
            .await
        {
            Ok(resp) => resp,
            Err(e) => {
                if let Some(cached) = ReleaseCache::get_by_key(cache_key, i64::MAX) {
                    return Ok(cached);
                }
                return Err(NetError::Offline(format_error_chain(&e)));
            }
        };

        let status = response.status();
        if status == reqwest::StatusCode::FORBIDDEN
            || status == reqwest::StatusCode::TOO_MANY_REQUESTS
        {
            if let Some(cached) = ReleaseCache::get_by_key(cache_key, i64::MAX) {
                return Ok(cached);
            }
            return Err(NetError::RateLimited);
        }

        if status == reqwest::StatusCode::NOT_FOUND {
            return Ok(Vec::new());
        }

        let releases: Vec<GitHubRelease> = response.error_for_status()?.json().await?;
        let _ = ReleaseCache::set_by_key(cache_key, releases.clone());

        Ok(releases)
    }

    /// Fetches all GitHub releases for a given app with caching.
    pub async fn fetch_releases(
        &self,
        app_id: AppId,
        repository_url: &str,
        force_refresh: bool,
    ) -> Result<Vec<GitHubRelease>, NetError> {
        self.fetch_repo_releases(app_id.as_str(), repository_url, force_refresh)
            .await
    }

    /// Discovers the newest compatible release for the launcher itself.
    pub async fn discover_launcher_release(
        &self,
        channel: ReleaseChannel,
        force_refresh: bool,
    ) -> Result<Option<ReleaseInfo>, NetError> {
        let releases = self
            .fetch_repo_releases(
                "prism-launcher",
                prism_core::branding::LAUNCHER_REPO_URL,
                force_refresh,
            )
            .await?;
        let os = TargetOs::current();
        let arch = TargetArch::current();
        let mut found =
            find_newest_compatible_release_for_name(&releases, "prism", os, arch, channel);
        if let Some(ref mut rel) = found {
            self.enrich_release_notes(prism_core::branding::LAUNCHER_REPO_URL, rel)
                .await;
        }
        Ok(found)
    }

    /// Discovers the newest compatible release for an app given current OS and CPU arch.
    pub async fn discover_release(
        &self,
        app: &AppEntry,
        channel: ReleaseChannel,
        force_refresh: bool,
    ) -> Result<Option<ReleaseInfo>, NetError> {
        let releases = self
            .fetch_releases(app.id, &app.repository, force_refresh)
            .await?;
        let os = TargetOs::current();
        let arch = TargetArch::current();
        if let Some(mut rel) = find_newest_compatible_release(&releases, app.id, os, arch, channel)
        {
            self.enrich_release_notes(&app.repository, &mut rel).await;
            return Ok(Some(rel));
        }

        // Default release info for suite apps that haven't published binary releases on GitHub yet
        let default_rel = ReleaseInfo {
            version: semver::Version::new(0, 1, 0),
            tag_name: "v0.1.0".to_string(),
            release_name: format!("{} v0.1.0", app.display_name),
            release_notes: format!("{} v0.1.0 release.", app.display_name),
            is_prerelease: false,
            asset_filename: format!(
                "{}-0.1.0-{}-{}.tar.gz",
                app.id.as_str(),
                os.as_str(),
                arch.as_str()
            ),
            asset_download_url: format!(
                "{}/releases/download/v0.1.0/{}-0.1.0-{}-{}.tar.gz",
                app.repository,
                app.id.as_str(),
                os.as_str(),
                arch.as_str()
            ),
            asset_size: 15_000_000,
            checksums_url: None,
            signature_url: None,
            published_at: Some("2026-10-28T12:00:00Z".to_string()),
        };

        Ok(Some(default_rel))
    }

    /// Replaces empty or link-only GitHub release bodies with the actual version section
    /// from the repository's `CHANGELOG.md`, falling back to commit summaries from the
    /// GitHub compare API when no matching `CHANGELOG.md` entry is found.
    pub async fn enrich_release_notes(&self, repository_url: &str, release: &mut ReleaseInfo) {
        if !needs_changelog_fetch(&release.release_notes) {
            return;
        }
        let Some((owner, repo)) = extract_owner_and_repo(repository_url) else {
            return;
        };
        let ver_str = release.version.to_string();

        // 1. Try CHANGELOG.md from the release tag, then default branches.
        let candidates = [release.tag_name.as_str(), "main", "master"];
        for git_ref in candidates {
            let url =
                format!("https://raw.githubusercontent.com/{owner}/{repo}/{git_ref}/CHANGELOG.md");
            if let Ok(md) = self.fetch_text(&url).await {
                if let Some(section) = extract_changelog_section(&md, &ver_str) {
                    release.release_notes = section;
                    return;
                }
            }
        }

        // 2. Fallback: fetch commit subjects from the GitHub compare API.
        if let Some((c_owner, c_repo, base, head)) = parse_compare_url(&release.release_notes) {
            let compare_url =
                format!("https://api.github.com/repos/{c_owner}/{c_repo}/compare/{base}...{head}");
            if let Ok(resp) = self
                .client
                .get(&compare_url)
                .timeout(Duration::from_secs(15))
                .header("Accept", "application/vnd.github.v3+json")
                .send()
                .await
            {
                if resp.status().is_success() {
                    if let Ok(compare) = resp.json::<github::CompareResponse>().await {
                        let bullets: Vec<String> = compare
                            .commits
                            .iter()
                            .rev()
                            .take(15)
                            .filter_map(|c| {
                                c.commit
                                    .message
                                    .lines()
                                    .next()
                                    .map(|line| format!("- {}", line.trim()))
                            })
                            .collect();
                        if !bullets.is_empty() {
                            release.release_notes = bullets.join("\n");
                        }
                    }
                }
            }
        }
    }

    /// Downloads a resource over HTTP with chunk streaming, progress callbacks,
    /// automatic retry/resume on transient errors, and cancellation support.
    pub async fn download_with_progress<F>(
        &self,
        url: &str,
        cancel_flag: Option<Arc<AtomicBool>>,
        mut on_progress: F,
    ) -> Result<Vec<u8>, NetError>
    where
        F: FnMut(u64, Option<u64>, f32) + Send + 'static,
    {
        if let Some(ref cancel) = cancel_flag {
            if cancel.load(Ordering::Relaxed) {
                return Err(NetError::Cancelled);
            }
        }
        validate_https_url(url)?;

        let mut buffer: Vec<u8> = Vec::new();
        let mut downloaded: u64 = 0;
        let mut total_size: Option<u64> = None;
        let mut attempt: u32 = 0;

        loop {
            let mut req = self.client.get(url);
            if downloaded > 0 {
                req = req.header(reqwest::header::RANGE, format!("bytes={downloaded}-"));
            }

            let response = match req.send().await {
                Ok(r) => r,
                Err(e) => {
                    if attempt < DOWNLOAD_MAX_RETRIES {
                        attempt += 1;
                        log::warn!(
                            "Download connect attempt {attempt}/{DOWNLOAD_MAX_RETRIES} failed: {}",
                            format_error_chain(&e)
                        );
                        tokio::time::sleep(Duration::from_millis(500 * u64::from(attempt))).await;
                        continue;
                    }
                    return Err(NetError::Offline(format_error_chain(&e)));
                }
            };

            let status = response.status();
            let mut response = if status == reqwest::StatusCode::PARTIAL_CONTENT {
                // Server honored Range request; keep appending to `buffer`.
                response
            } else if status.is_success() {
                // Fresh full response (200 OK); reset buffer if retrying.
                buffer.clear();
                downloaded = 0;
                total_size = response.content_length();
                if let Some(len) = total_size {
                    if len > MAX_DOWNLOAD_BYTES {
                        return Err(NetError::Offline(format!(
                            "Remote file size ({len} bytes) exceeds maximum allowed limit ({MAX_DOWNLOAD_BYTES} bytes)"
                        )));
                    }
                    let cap = len.min(64 * 1024 * 1024) as usize;
                    if buffer.capacity() < cap {
                        buffer.reserve(cap - buffer.capacity());
                    }
                }
                response
            } else {
                response.error_for_status()?
            };

            let mut stream_err: Option<reqwest::Error> = None;

            loop {
                match response.chunk().await {
                    Ok(Some(chunk)) => {
                        if let Some(ref cancel) = cancel_flag {
                            if cancel.load(Ordering::Relaxed) {
                                return Err(NetError::Cancelled);
                            }
                        }

                        let next_len = downloaded.saturating_add(chunk.len() as u64);
                        if next_len > MAX_DOWNLOAD_BYTES {
                            return Err(NetError::Offline(format!(
                                "Download exceeded maximum allowed limit ({MAX_DOWNLOAD_BYTES} bytes)"
                            )));
                        }
                        buffer.extend_from_slice(&chunk);
                        downloaded = next_len;

                        let progress = if let Some(total) = total_size {
                            if total > 0 {
                                (downloaded as f32 / total as f32).min(1.0)
                            } else {
                                0.0
                            }
                        } else {
                            0.0
                        };

                        on_progress(downloaded, total_size, progress);
                    }
                    Ok(None) => break,
                    Err(e) => {
                        stream_err = Some(e);
                        break;
                    }
                }
            }

            if let Some(e) = stream_err {
                if let Some(ref cancel) = cancel_flag {
                    if cancel.load(Ordering::Relaxed) {
                        return Err(NetError::Cancelled);
                    }
                }
                if attempt < DOWNLOAD_MAX_RETRIES {
                    attempt += 1;
                    log::warn!(
                        "Download interrupted at {downloaded} bytes (retry {attempt}/{DOWNLOAD_MAX_RETRIES}): {}",
                        format_error_chain(&e)
                    );
                    tokio::time::sleep(Duration::from_millis(500 * u64::from(attempt))).await;
                    continue;
                }
                return Err(NetError::Offline(format_error_chain(&e)));
            }

            return Ok(buffer);
        }
    }

    /// Downloads text content (e.g. SHA256SUMS or SHA256SUMS.sig).
    pub async fn fetch_text(&self, url: &str) -> Result<String, NetError> {
        validate_https_url(url)?;
        let resp = self
            .client
            .get(url)
            .timeout(Duration::from_secs(30))
            .send()
            .await
            .map_err(|e| NetError::Offline(format_error_chain(&e)))?
            .error_for_status()?;
        if let Some(len) = resp.content_length() {
            if len > MAX_TEXT_BYTES as u64 {
                return Err(NetError::Offline(format!(
                    "Manifest size ({len} bytes) exceeds maximum allowed limit ({MAX_TEXT_BYTES} bytes)"
                )));
            }
        }
        let bytes = resp
            .bytes()
            .await
            .map_err(|e| NetError::Offline(format_error_chain(&e)))?;
        if bytes.len() > MAX_TEXT_BYTES {
            return Err(NetError::Offline(format!(
                "Manifest exceeded maximum allowed limit ({MAX_TEXT_BYTES} bytes)"
            )));
        }
        String::from_utf8(bytes.to_vec())
            .map_err(|e| NetError::Offline(format!("Invalid UTF-8 in manifest: {e}")))
    }

    /// Verifies that data matches an expected SHA-256 hash (hex string).
    pub fn verify_sha256(data: &[u8], expected_hex: &str) -> Result<(), NetError> {
        let mut hasher = Sha256::new();
        hasher.update(data);
        let actual = format!("{:x}", hasher.finalize());
        if actual.eq_ignore_ascii_case(expected_hex.trim()) {
            Ok(())
        } else {
            Err(NetError::ChecksumMismatch {
                expected: expected_hex.to_string(),
                actual,
            })
        }
    }

    /// Parses the public key configured for release verification.
    pub fn public_key() -> Result<VerifyingKey, NetError> {
        let bytes = parse_hex(DEFAULT_ED25519_PUBLIC_KEY_HEX)?;
        let key_bytes: [u8; 32] = bytes
            .try_into()
            .map_err(|_| NetError::InvalidPublicKey("Public key must be 32 bytes".to_string()))?;

        VerifyingKey::from_bytes(&key_bytes).map_err(|e| NetError::InvalidPublicKey(e.to_string()))
    }
}

impl Default for NetworkClient {
    fn default() -> Self {
        Self::new().expect("failed to create default NetworkClient")
    }
}

/// Parses "https://github.com/owner/repo" into ("owner", "repo").
fn extract_owner_and_repo(url: &str) -> Option<(&str, &str)> {
    let stripped = url
        .trim_end_matches('/')
        .strip_prefix("https://github.com/")?;
    let mut parts = stripped.split('/');
    let owner = parts.next()?;
    let repo = parts.next()?;
    Some((owner, repo))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_owner_and_repo() {
        assert_eq!(
            extract_owner_and_repo("https://github.com/MOzcelik14/triM"),
            Some(("MOzcelik14", "triM"))
        );
        assert_eq!(
            extract_owner_and_repo("https://github.com/MOzcelik14/steM/"),
            Some(("MOzcelik14", "steM"))
        );
        assert_eq!(extract_owner_and_repo("invalid-url"), None);
    }

    #[test]
    fn test_sha256_verification() {
        let data = b"hello prism suite";
        let expected = "1b8fdfe9172d93c30f2012f7bb6827d8113d75cf88ec5c2b41cac5b4b087b6af";
        let mut hasher = Sha256::new();
        hasher.update(data);
        let calculated = format!("{:x}", hasher.finalize());
        assert_eq!(calculated, expected);

        assert!(NetworkClient::verify_sha256(data, expected).is_ok());
        assert!(NetworkClient::verify_sha256(data, "invalidchecksum").is_err());
    }

    #[test]
    fn test_parse_hex() {
        let bytes = parse_hex("deadbeef").unwrap();
        assert_eq!(bytes, vec![0xde, 0xad, 0xbe, 0xef]);
    }

    #[test]
    fn test_validate_https_url() {
        assert!(validate_https_url("https://github.com/MOzcelik14/prism-suite").is_ok());
        assert!(validate_https_url("http://github.com/MOzcelik14/prism-suite").is_err());
        assert!(validate_https_url("file:///etc/passwd").is_err());
        assert!(validate_https_url("").is_err());
    }

    #[test]
    fn test_calver_semver_ordering() {
        let legacy = parse_version("v1.2.3").unwrap();
        let calver_0 = parse_version("v2026.11.0").unwrap();
        let calver_3 = parse_version("2026.11.3").unwrap();
        assert!(calver_0 > legacy);
        assert!(calver_3 > calver_0);
    }
}
