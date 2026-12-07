use serde::{Deserialize, de::DeserializeOwned};
use std::sync::mpsc::{self, Receiver};

const API: &str = "https://api.github.com/repos/TunahanDso/pic_rust";
const WEB: &str = "https://github.com/TunahanDso/pic_rust";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    draft: bool,
    prerelease: bool,
}
#[derive(Deserialize)]
struct Run {
    id: u64,
    head_branch: String,
    event: String,
    conclusion: Option<String>,
}
#[derive(Deserialize)]
struct Runs { workflow_runs: Vec<Run> }
#[derive(Deserialize)]
struct Artifact { id: u64, name: String, expired: bool, digest: Option<String> }
#[derive(Deserialize)]
struct Artifacts { artifacts: Vec<Artifact> }
#[derive(Clone, Debug)]
pub struct Info {
    pub version: String,
    pub url: String,
    pub available: bool,
    pub preview_build: bool,
}

pub fn newer(current: &str, tag: &str) -> bool {
    let a = semver::Version::parse(current);
    let b = semver::Version::parse(tag.trim_start_matches("rs-code-v").trim_start_matches('v'));
    matches!((a, b), (Ok(a), Ok(b)) if b > a)
}

fn get<T: DeserializeOwned>(agent: &ureq::Agent, path: &str) -> Result<T, String> {
    agent.get(&format!("{API}{path}"))
        .set("User-Agent", "Tunix-RS-Code")
        .set("Accept", "application/vnd.github+json")
        .call().map_err(|e| e.to_string())?
        .into_json().map_err(|e| e.to_string())
}

fn eligible(run: &Run) -> bool {
    run.event == "push" && run.conclusion.as_deref() == Some("success")
        && matches!(run.head_branch.as_str(), "main" | "feature/device-lab-encyclopedia")
}

// Match the launcher's first usable Windows artifact from successful push runs.
fn artifact_info(run: &Run, artifact: &Artifact, current: &str) -> Option<Info> {
    if !eligible(run) || artifact.expired
        || !artifact.digest.as_deref().is_some_and(|d| d.strip_prefix("sha256:").is_some_and(|h|h.len()==64&&h.bytes().all(|b|b.is_ascii_hexdigit()))) {
        return None;
    }
    let version = artifact.name.strip_prefix("RSCode-v")?.strip_suffix("-windows")?;
    semver::Version::parse(version).ok()?;
    Some(Info {
        version: version.into(),
        url: format!("{WEB}/actions/runs/{}/artifacts/{}", run.id, artifact.id),
        available: newer(current, version),
        preview_build: true,
    })
}

pub fn check(preview: bool) -> Receiver<Result<Option<Info>, String>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = (|| {
            let agent = ureq::AgentBuilder::new()
                .timeout(std::time::Duration::from_secs(15)).build();
            if preview {
                let runs: Runs = get(&agent,
                    "/actions/workflows/rs-code-windows.yml/runs?event=push&status=success&per_page=30")?;
                for run in runs.workflow_runs.iter().filter(|r| eligible(r)) {
                    let artifacts: Artifacts = get(&agent, &format!("/actions/runs/{}/artifacts", run.id))?;
                    for artifact in artifacts.artifacts {
                        if let Some(info) = artifact_info(run, &artifact, crate::project::IDE_VERSION) {
                            return Ok(Some(info));
                        }
                    }
                }
                return Ok(None);
            }
            let releases: Vec<Release> = get(&agent, "/releases?per_page=30")?;
            let best = releases.into_iter()
                .filter(|r| !r.draft && !r.prerelease
                    && r.html_url.starts_with(&format!("{WEB}/releases/tag/")))
                .filter_map(|r| {
                    let version = semver::Version::parse(r.tag_name.strip_prefix("rs-code-v")?).ok()?;
                    if !version.pre.is_empty() { return None; }
                    Some((version, r))
                }).max_by(|a,b| a.0.cmp(&b.0));
            Ok(best.map(|(version, release)| Info {
                available: newer(crate::project::IDE_VERSION, &release.tag_name),
                version: version.to_string(),
                url: release.html_url,
                preview_build: false,
            }))
        })();
        let _ = tx.send(result);
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_requires_successful_trusted_push_and_live_versioned_artifact() {
        let mut run = Run { id: 8, head_branch: "feature/device-lab-encyclopedia".into(),
            event: "push".into(), conclusion: Some("success".into()) };
        let mut artifact = Artifact { id: 9, name: "RSCode-v5.0.0-alpha.22-windows".into(),
            expired: false, digest: Some(format!("sha256:{}", "a".repeat(64))) };
        let info = artifact_info(&run, &artifact, "5.0.0-alpha.21").unwrap();
        assert!(info.available);
        assert!(info.url.ends_with("/runs/8/artifacts/9"));
        assert!(!artifact_info(&run, &artifact, "5.0.0-alpha.22").unwrap().available);
        artifact.expired = true;
        assert!(artifact_info(&run, &artifact, "1.0.0").is_none());
        artifact.expired = false;
        run.event = "pull_request".into();
        assert!(artifact_info(&run, &artifact, "1.0.0").is_none());
        run.event = "push".into();
        run.head_branch = "unreviewed".into();
        assert!(artifact_info(&run, &artifact, "1.0.0").is_none());
        run.head_branch = "main".into();
        run.conclusion = Some("failure".into());
        assert!(artifact_info(&run, &artifact, "1.0.0").is_none());
        run.conclusion = Some("success".into());
        artifact.name = "RSCode-vinvalid-windows".into();
        assert!(artifact_info(&run, &artifact, "1.0.0").is_none());
        artifact.name = "TunixLauncher-windows".into();
        assert!(artifact_info(&run, &artifact, "1.0.0").is_none());
    }
    #[test]
    fn semantic_ordering() {
        assert!(newer("5.0.0-alpha.9", "5.0.0-alpha.22"));
        assert!(!newer("5.0.0", "5.0.0-alpha.22"));
        assert!(!newer("5.0.0", "bad"));
    }
}

#[cfg(windows)]
pub fn previous_installation() -> Option<std::path::PathBuf> {
    let root = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
        .join("Tunix").join("RSCode").canonicalize().ok()?;
    let current = std::env::current_exe().ok()?.canonicalize().ok()?;
    let directory = current.parent()?;
    if directory.parent()? != root { return None; }
    let current_id: u64 = directory.file_name()?.to_str()?.parse().ok()?;
    root.read_dir().ok()?.filter_map(Result::ok).filter_map(|entry| {
        let id: u64 = entry.file_name().to_str()?.parse().ok()?;
        let binary = entry.path().join("RSCode.exe");
        (id < current_id && entry.file_type().ok()?.is_dir() && binary.is_file()).then_some((id, binary))
    }).max_by_key(|item| item.0).map(|item| item.1)
}
