use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub const YEAR: u16 = 2026;

// AoC asks automated tools to identify themselves; override with AOC_USER_AGENT to add contact info
const USER_AGENT: &str = "AoC2026 rust scaffolding (personal input fetcher)";

/// The project root, where Cargo.toml lives.
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn input_path(day: u8) -> PathBuf {
    root().join("inputs").join(format!("day{day:02}.txt"))
}

/// The puzzle input for `day`: the file passed as first argument if any (e.g. an example),
/// else inputs/dayNN.txt, downloaded on first use. Exits with a message when neither works.
pub fn input(day: u8) -> String {
    let result = match std::env::args().nth(1) {
        Some(path) => fs::read_to_string(&path).map_err(|e| format!("couldn't read {path}: {e}")),
        None => load(day),
    };
    result.unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1)
    })
}

fn load(day: u8) -> Result<String, String> {
    let path = input_path(day);
    if !path.exists() {
        fetch_input(day)?;
    }
    fs::read_to_string(&path).map_err(|e| format!("couldn't read {}: {e}", path.display()))
}

/// Downloads the input for `day` to inputs/dayNN.txt with curl, using the session cookie
/// from AOC_SESSION or the .session file in the project root.
pub fn fetch_input(day: u8) -> Result<PathBuf, String> {
    let session = session().ok_or(
        "no session cookie: set AOC_SESSION or put the value of your adventofcode.com `session` cookie into .session",
    )?;
    let user_agent = std::env::var("AOC_USER_AGENT").unwrap_or_else(|_| USER_AGENT.to_string());
    let url = format!("https://adventofcode.com/{YEAR}/day/{day}/input");

    // the cookie goes in through stdin (-H @-) so it doesn't show up in the process list
    let mut curl = Command::new("curl")
        .args(["--silent", "--show-error", "--fail", "--header", "@-"])
        .args(["--user-agent", &user_agent, &url])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("couldn't run curl: {e}"))?;
    curl.stdin
        .take()
        .unwrap()
        .write_all(format!("Cookie: session={session}\n").as_bytes())
        .map_err(|e| format!("couldn't talk to curl: {e}"))?;
    let output = curl.wait_with_output().map_err(|e| format!("curl failed: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("downloading {url} failed (not unlocked yet, or session expired?): {}", stderr.trim()));
    }

    let path = input_path(day);
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(&path, &output.stdout).map_err(|e| format!("couldn't write {}: {e}", path.display()))?;
    Ok(path)
}

fn session() -> Option<String> {
    std::env::var("AOC_SESSION")
        .ok()
        .or_else(|| fs::read_to_string(root().join(".session")).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}
