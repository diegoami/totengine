//! Headless experiment manifests, format 1 (#203, generated-world slice).
//! Design and usage: docs/experiment-manifests.md.
//!
//! A manifest declares one start (a generated world from a Rules file), the
//! policy, the number of rounds, a list of seeds (random variation) and a list
//! of named variants (deliberate parameter changes). `check` validates it and
//! expands the runs; `run` executes every run headlessly, writes one verifiable
//! `.totrec` recording per run and deterministic summaries, and never
//! overwrites existing output. Scenario starts wait for admitted scenario
//! entry (#197); mixed per-civilization policies are rejected because
//! campaigns run one policy for every civilization.
//!
//! Batches (#204, generated worlds): `resume` finishes an interrupted `run`,
//! `compare` names the first order where two recordings differ, and `report`
//! summarizes stop and stall facts without claiming any objective outcome.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use engine::campaign::{AiPolicy, Campaign, MAX_ROUNDS};
use engine::newgame::NewGameConfig;
use serde::Deserialize;
use serde_json::{json, Value};

pub(crate) const FORMAT: &str = "totengine-experiment 1";
pub(crate) const SUMMARY_FORMAT: &str = "totengine-experiment-summary 1";
/// `batch.json`: what an output folder was created for, so `resume` can
/// reject a changed manifest.
const BATCH_FORMAT: &str = "totengine-experiment-batch 1";
const REPORT_FORMAT: &str = "totengine-experiment-report 1";
const BATCH_FILE: &str = "batch.json";
/// Prefix of `tot_record::write_new`'s temporary files. One that is still
/// there is a write that never finished.
const PARTIAL_PREFIX: &str = ".totrec-partial-";
/// Default for `report --stall-rounds`.
const STALL_ROUNDS: u32 = 10;
/// Runs one manifest may expand to.
const MAX_RUNS: usize = 256;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format: String,
    name: String,
    /// Optional engine version pin; must equal this build when given.
    #[serde(default)]
    engine: Option<String>,
    start: Start,
    #[serde(default)]
    policies: Policies,
    rounds: u32,
    seeds: Vec<u32>,
    #[serde(default)]
    variants: Vec<Variant>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Start {
    Generated {
        /// Rules.txt, relative to the manifest's folder.
        rules: String,
        /// Optional `<len> <fnv>` pin of the canonical Rules.
        #[serde(default)]
        rules_identity: Option<String>,
        #[serde(default)]
        width: Option<u16>,
        #[serde(default)]
        height: Option<u16>,
        #[serde(default)]
        land_percent: Option<u8>,
        #[serde(default)]
        civilizations: Option<u8>,
        #[serde(default)]
        difficulty: Option<u8>,
        /// The new-game choices (#567).
        #[serde(default)]
        choices: Option<crate::Choices>,
    },
    Scenario {
        #[allow(dead_code)]
        path: String,
    },
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Policies {
    #[serde(default)]
    default: Option<String>,
    /// Per-civilization policies; only accepted when they all equal the
    /// default, since campaigns run one policy for every civilization.
    #[serde(default)]
    per_civ: BTreeMap<String, String>,
}

/// A deliberate change from the base start. Fields left out keep the base.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Variant {
    name: String,
    #[serde(default)]
    width: Option<u16>,
    #[serde(default)]
    height: Option<u16>,
    #[serde(default)]
    land_percent: Option<u8>,
    #[serde(default)]
    civilizations: Option<u8>,
    #[serde(default)]
    difficulty: Option<u8>,
    #[serde(default)]
    choices: Option<crate::Choices>,
    #[serde(default)]
    policy: Option<String>,
}

/// One expanded run.
pub(crate) struct Run {
    id: String,
    variant: String,
    seed: u32,
    /// Parameters this run's variant deliberately changed from the base.
    changed: BTreeMap<&'static str, Value>,
    config: NewGameConfig,
    policy: AiPolicy,
}

/// A validated manifest with its runs.
pub(crate) struct Plan {
    name: String,
    manifest_identity: String,
    rules_path: PathBuf,
    rules: tot_kit::Rules,
    rules_identity: String,
    rounds: u32,
    runs: Vec<Run>,
}

fn policy(id: &str) -> Result<AiPolicy, String> {
    AiPolicy::parse(id).map_err(|e| format!("policy {id:?}: {e}"))
}

/// Parse and validate a manifest and expand its runs. Every run's setup is
/// constructed once, so an invalid world or policy fails here, not mid-batch.
pub(crate) fn plan(manifest_path: &Path) -> Result<Plan, String> {
    let text = std::fs::read_to_string(manifest_path)
        .map_err(|e| format!("read {}: {e}", manifest_path.display()))?;
    let m: Manifest = serde_json::from_str(&text).map_err(|e| format!("invalid manifest: {e}"))?;
    if m.format != FORMAT {
        return Err(format!(
            "unsupported manifest format {:?}; this build reads {FORMAT:?}",
            m.format
        ));
    }
    if m.name.is_empty() || m.name.len() > 80 || m.name.chars().any(char::is_control) {
        return Err("name must be a non-empty single line of at most 80 bytes".into());
    }
    if let Some(engine) = &m.engine {
        if engine != env!("CARGO_PKG_VERSION") {
            return Err(format!(
                "manifest pins engine {engine}, this build is {}",
                env!("CARGO_PKG_VERSION")
            ));
        }
    }
    let (rules_rel, pin, base) = match m.start {
        Start::Scenario { .. } => return Err(
            "scenario starts need admitted scenario entry (#197); only generated starts run now"
                .into(),
        ),
        Start::Generated {
            rules,
            rules_identity,
            width,
            height,
            land_percent,
            civilizations,
            difficulty,
            choices,
        } => {
            let mut config = NewGameConfig::default();
            if let Some(v) = width {
                config.world.width = v;
            }
            if let Some(v) = height {
                config.world.height = v;
            }
            if let Some(v) = land_percent {
                config.world.land_percent = v;
            }
            if let Some(v) = civilizations {
                config.civilizations = v;
            }
            if let Some(v) = difficulty {
                config.difficulty = v;
            }
            if let Some(v) = choices {
                v.apply(&mut config)?;
            }
            (rules, rules_identity, config)
        }
    };
    let base_policy = policy(m.policies.default.as_deref().unwrap_or("builtin-1"))?;
    for (civ, id) in &m.policies.per_civ {
        if policy(id)? != base_policy {
            return Err(format!(
                "per-civilization policy for civ {civ} ({id}) differs from the default ({}); \
                 campaigns run one policy for every civilization, so mixed policies are not supported yet",
                base_policy.id()
            ));
        }
    }
    if m.rounds == 0 || m.rounds > MAX_ROUNDS {
        return Err(format!("rounds must be 1..={MAX_ROUNDS}"));
    }
    if m.seeds.is_empty() {
        return Err("seeds must list at least one seed".into());
    }
    let mut unique = m.seeds.clone();
    unique.sort_unstable();
    unique.dedup();
    if unique.len() != m.seeds.len() {
        return Err("seeds must not repeat".into());
    }
    let mut names: Vec<&str> = m.variants.iter().map(|v| v.name.as_str()).collect();
    names.sort_unstable();
    if names.windows(2).any(|w| w[0] == w[1]) || names.contains(&"base") {
        return Err("variant names must be unique and must not be \"base\"".into());
    }
    if m.variants.iter().any(|v| {
        v.name.is_empty()
            || !v
                .name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    }) {
        return Err("variant names use letters, digits, - and _ only".into());
    }
    let variants: Vec<Variant> = if m.variants.is_empty() {
        vec![Variant {
            name: "base".into(),
            width: None,
            height: None,
            land_percent: None,
            civilizations: None,
            difficulty: None,
            choices: None,
            policy: None,
        }]
    } else {
        m.variants.clone()
    };
    if variants.len() * m.seeds.len() > MAX_RUNS {
        return Err(format!(
            "{} variants x {} seeds exceeds {MAX_RUNS} runs",
            variants.len(),
            m.seeds.len()
        ));
    }
    let dir = manifest_path.parent().unwrap_or(Path::new("."));
    let rules_path = dir.join(&rules_rel);
    let bytes =
        std::fs::read(&rules_path).map_err(|e| format!("read {}: {e}", rules_path.display()))?;
    let rules = tot_kit::parse_rules(&tot_kit::latin1(&bytes));
    let rules_identity = tot_record::rules_identity(&rules);
    if let Some(pin) = pin {
        if pin != rules_identity {
            return Err(format!(
                "Rules identity differs: manifest pins {pin}, {} is {rules_identity}",
                rules_path.display()
            ));
        }
    }
    let mut runs = Vec::new();
    for variant in &variants {
        let mut changed = BTreeMap::new();
        let mut config = base;
        if let Some(v) = variant.width {
            config.world.width = v;
            changed.insert("width", json!(v));
        }
        if let Some(v) = variant.height {
            config.world.height = v;
            changed.insert("height", json!(v));
        }
        if let Some(v) = variant.land_percent {
            config.world.land_percent = v;
            changed.insert("land_percent", json!(v));
        }
        if let Some(v) = variant.civilizations {
            config.civilizations = v;
            changed.insert("civilizations", json!(v));
        }
        if let Some(v) = variant.difficulty {
            config.difficulty = v;
            changed.insert("difficulty", json!(v));
        }
        if let Some(v) = &variant.choices {
            v.apply(&mut config)?;
            changed.insert("choices", json!(v));
        }
        let run_policy = match &variant.policy {
            Some(id) => {
                changed.insert("policy", json!(id));
                policy(id)?
            }
            None => base_policy,
        };
        for &seed in &m.seeds {
            let mut config = config;
            config.world.seed = seed;
            config.gameplay_seed = seed;
            let id = format!("{}-s{seed}", variant.name);
            // Construct the start now: invalid setups fail validation.
            Campaign::with_policy(config, rules.clone(), run_policy)
                .map_err(|e| format!("run {id}: {e}"))?;
            runs.push(Run {
                id,
                variant: variant.name.clone(),
                seed,
                changed: changed.clone(),
                config,
                policy: run_policy,
            });
        }
    }
    Ok(Plan {
        name: m.name,
        manifest_identity: tot_record::identity(&text),
        rules_path,
        rules,
        rules_identity,
        rounds: m.rounds,
        runs,
    })
}

impl Plan {
    /// `totctl experiment check` output.
    pub(crate) fn describe(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "experiment  : {} ({FORMAT})", self.name);
        let _ = writeln!(out, "manifest    : {}", self.manifest_identity);
        let _ = writeln!(out, "engine      : {}", env!("CARGO_PKG_VERSION"));
        let _ = writeln!(
            out,
            "rules       : {} ({})",
            self.rules_identity,
            self.rules_path
                .file_name()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_default()
        );
        let _ = writeln!(out, "rounds      : {}", self.rounds);
        let _ = writeln!(out, "runs        : {}", self.runs.len());
        for run in &self.runs {
            let _ = writeln!(
                out,
                "  {:<24} seed {:<10} policy {:<9} setup {}  changed {}",
                run.id,
                run.seed,
                run.policy.id(),
                run.config.descriptor(),
                changed_text(&run.changed)
            );
        }
        out
    }

    /// Execute every run into `out_dir`, which must not exist yet. Each run
    /// writes `<id>.totrec`; `summary.json` and `summary.txt` follow. A run
    /// that fails is reported as failed, never as a result.
    pub(crate) fn run(&self, out_dir: &Path) -> Result<String, String> {
        std::fs::create_dir(out_dir).map_err(|e| {
            format!(
                "create {}: {e} (outputs are never overwritten; choose a new folder)",
                out_dir.display()
            )
        })?;
        tot_record::write_new(&out_dir.join(BATCH_FILE), &self.batch_text()?)?;
        let results = self.runs.iter().map(|r| self.attempt(r, out_dir)).collect();
        self.write_summaries(out_dir, results)
    }

    /// Finish the batch in `out_dir`: keep every finished recording that
    /// verifies, run the rest, and leave one that does not verify as it is.
    /// Returns the report text and whether every run is accounted for.
    pub(crate) fn resume(&self, out_dir: &Path) -> Result<(String, bool), String> {
        let partials = self.accept_folder(out_dir)?;
        let mut out = String::new();
        let _ = writeln!(
            out,
            "resume      : {} (manifest {})",
            self.name, self.manifest_identity
        );
        for (name, len) in partials {
            std::fs::remove_file(out_dir.join(&name))
                .map_err(|e| format!("remove partial write {name}: {e}"))?;
            let _ = writeln!(out, "removed     : partial write {name} ({len} bytes)");
        }
        if !out_dir.join(BATCH_FILE).exists() {
            tot_record::write_new(&out_dir.join(BATCH_FILE), &self.batch_text()?)?;
        }
        let mut results = Vec::new();
        let mut rejected = 0usize;
        for run in &self.runs {
            let recording = out_dir.join(format!("{}.totrec", run.id));
            let marker = out_dir.join(marker_name(&run.id));
            let interrupted = marker.exists();
            let note = if recording.symlink_metadata().is_ok() {
                match self.check_finished(run, &recording) {
                    Ok(result) => {
                        if interrupted {
                            remove_marker(&marker)?;
                        }
                        results.push(result);
                        "kept (recording verified)".to_string()
                    }
                    Err(error) => {
                        rejected += 1;
                        format!(
                            "REJECTED, left as it is: {}.totrec does not verify: {error}",
                            run.id
                        )
                    }
                }
            } else {
                let result = self.attempt(run, out_dir);
                let why = if interrupted {
                    "rerun (was interrupted while running)"
                } else {
                    "run (no recording)"
                };
                let failed = result["status"] == "failed";
                let note = if failed {
                    format!(
                        "{why}: FAILED: {}",
                        result["error"].as_str().unwrap_or_default()
                    )
                } else {
                    why.to_string()
                };
                results.push(result);
                note
            };
            let _ = writeln!(out, "  {:<24} {note}", run.id);
        }
        if rejected > 0 {
            let _ = writeln!(
                out,
                "incomplete  : {rejected} of {} runs rejected; no summary written. Move the \
                 rejected files elsewhere and resume again to rerun them.",
                self.runs.len()
            );
            return Ok((out, false));
        }
        out.push_str(&self.write_summaries(out_dir, results)?);
        Ok((out, true))
    }

    /// Check that `out_dir` belongs to this plan, without writing anything.
    /// Returns the partial writes found there, with their sizes.
    fn accept_folder(&self, out_dir: &Path) -> Result<Vec<(String, u64)>, String> {
        let read = |e: std::io::Error| format!("read {}: {e}", out_dir.display());
        let mut partials = Vec::new();
        let mut others = 0usize;
        for entry in std::fs::read_dir(out_dir).map_err(read)? {
            let entry = entry.map_err(read)?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with(PARTIAL_PREFIX) {
                partials.push((name, entry.metadata().map_err(read)?.len()));
            } else {
                others += 1;
            }
        }
        partials.sort();
        let path = out_dir.join(BATCH_FILE);
        if path.symlink_metadata().is_err() {
            // Interrupted before batch.json was in place: nothing to lose.
            if others == 0 {
                return Ok(partials);
            }
            return Err(format!(
                "{} has no {BATCH_FILE}, so it cannot be resumed (folders written before \
                 resume existed have none); run into a new folder",
                out_dir.display()
            ));
        }
        let found = tot_record::read_limited(&path)?;
        let want = self.batch_text()?;
        if found == want {
            return Ok(partials);
        }
        let found: Value =
            serde_json::from_str(&found).map_err(|e| format!("invalid {}: {e}", path.display()))?;
        let want: Value = serde_json::from_str(&want).map_err(|e| e.to_string())?;
        let differs: Vec<String> = [
            "format",
            "experiment",
            "manifest",
            "engine",
            "rules",
            "rounds",
            "runs",
        ]
        .iter()
        .filter(|k| found[**k] != want[**k])
        .map(|k| format!("{k} (folder {}, now {})", found[*k], want[*k]))
        .collect();
        Err(format!(
            "{} was created for a different batch; nothing was changed. Differs: {}",
            out_dir.display(),
            if differs.is_empty() {
                format!("{BATCH_FILE} text")
            } else {
                differs.join("; ")
            }
        ))
    }

    fn batch_text(&self) -> Result<String, String> {
        let batch = json!({
            "format": BATCH_FORMAT,
            "experiment": self.name,
            "manifest": self.manifest_identity,
            "engine": env!("CARGO_PKG_VERSION"),
            "rules": self.rules_identity,
            "rounds": self.rounds,
            "runs": self.runs.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        });
        Ok(serde_json::to_string_pretty(&batch).map_err(|e| e.to_string())? + "\n")
    }

    /// Run one case. The `<id>.running` marker exists only while it runs, so
    /// `resume` can tell an interrupted run from one never started.
    fn attempt(&self, run: &Run, out_dir: &Path) -> Value {
        let marker = out_dir.join(marker_name(&run.id));
        let result = std::fs::write(&marker, "run in progress\n")
            .map_err(|e| format!("write {}: {e}", marker.display()))
            .and_then(|()| self.execute(run, out_dir))
            .and_then(|result| remove_marker(&marker).map(|()| result));
        result.unwrap_or_else(|error| {
            let _ = std::fs::remove_file(&marker);
            json!({"id": run.id, "variant": run.variant, "seed": run.seed,
                   "status": "failed", "error": error})
        })
    }

    /// Write `summary.json` and `summary.txt`. Existing ones are kept when
    /// identical and are otherwise an error, never replaced.
    fn write_summaries(&self, out_dir: &Path, results: Vec<Value>) -> Result<String, String> {
        let summary = json!({
            "format": SUMMARY_FORMAT,
            "experiment": self.name,
            "manifest": self.manifest_identity,
            "engine": env!("CARGO_PKG_VERSION"),
            "rules": self.rules_identity,
            "rounds": self.rounds,
            "runs": results,
        });
        let json_text = serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())? + "\n";
        let text = summary_text(&summary);
        for (name, body) in [("summary.json", &json_text), ("summary.txt", &text)] {
            let path = out_dir.join(name);
            if path.symlink_metadata().is_err() {
                tot_record::write_new(&path, body)?;
            } else if tot_record::read_limited(&path)? != *body {
                return Err(format!(
                    "existing {} differs from the batch's results; it is left as it is \
                     (move it elsewhere and resume to write it again)",
                    path.display()
                ));
            }
        }
        Ok(text)
    }

    fn producer(&self, run: &Run) -> String {
        format!("totctl experiment {}: run {}", self.name, run.id)
    }

    fn execute(&self, run: &Run, out_dir: &Path) -> Result<Value, String> {
        let mut campaign = Campaign::with_policy(run.config, self.rules.clone(), run.policy)?;
        let outcome = campaign.advance(self.rounds)?;
        let stop = tot_record::StopReason::from(outcome);
        let bundle = tot_record::Bundle::campaign(&campaign, stop, &self.producer(run), None);
        let text = bundle.encode()?;
        tot_record::write_new(&out_dir.join(format!("{}.totrec", run.id)), &text)?;
        Ok(completed(run, &campaign, stop, &text))
    }

    /// Accept a finished recording only if replaying it gives exactly the
    /// file this run writes.
    fn check_finished(&self, run: &Run, path: &Path) -> Result<Value, String> {
        let text = tot_record::read_limited(path)?;
        let bundle = tot_record::Bundle::decode(&text)?;
        let m = &bundle.manifest;
        let producer = self.producer(run);
        for (what, found, want) in [
            ("producer", &m.producer, &producer),
            ("engine", &m.engine, &env!("CARGO_PKG_VERSION").to_string()),
            ("Rules identity", &m.rules, &self.rules_identity),
            ("setup", &m.setup, &run.config.descriptor()),
            ("policy", &m.policy, &run.policy.id().to_string()),
        ] {
            if found != want {
                return Err(format!("{what} is {found:?}, this run has {want:?}"));
            }
        }
        let gameplay = bundle.gameplay.as_deref().ok_or("no gameplay section")?;
        let campaign = Campaign::restore(self.rules.clone(), gameplay)?;
        if campaign.config().descriptor() != run.config.descriptor()
            || campaign.policy() != run.policy
        {
            return Err("the checkpoint's setup or policy is not this run's".into());
        }
        let ended_early = campaign.rounds() < self.rounds
            && campaign.outcome() != engine::campaign::Outcome::TurnLimit;
        if campaign.rounds() != self.rounds && !ended_early {
            return Err(format!(
                "it stops at round {} of {}",
                campaign.rounds(),
                self.rounds
            ));
        }
        let stop = tot_record::StopReason::from(campaign.outcome());
        if tot_record::Bundle::campaign(&campaign, stop, &producer, None).encode()? != text {
            return Err("its labels or sections differ from what this run writes".into());
        }
        Ok(completed(run, &campaign, stop, &text))
    }
}

fn marker_name(id: &str) -> String {
    format!("{id}.running")
}

fn remove_marker(path: &Path) -> Result<(), String> {
    std::fs::remove_file(path).map_err(|e| format!("remove {}: {e}", path.display()))
}

/// The summary entry of a completed run whose recording is `text`.
fn completed(run: &Run, campaign: &Campaign, stop: tot_record::StopReason, text: &str) -> Value {
    let world = &campaign.game.world;
    json!({
        "id": run.id,
        "variant": run.variant,
        "seed": run.seed,
        "changed": run.changed,
        "status": "completed",
        "policy": run.policy.id(),
        "setup": campaign.config().descriptor(),
        "rounds": campaign.rounds(),
        "stop": format!("{stop:?}"),
        "fingerprint": format!("{:016x}", world.checksum()),
        "living_civs": world.living_civs(),
        "cities": world.cities.iter().filter(|c| c.city_id != 0).count(),
        "units": world.units.iter().filter(|u| u.id != 0).count(),
        "recording": format!("{}.totrec", run.id),
        "recording_identity": tot_record::identity(text),
    })
}

fn changed_text(changed: &BTreeMap<&'static str, Value>) -> String {
    if changed.is_empty() {
        "-".into()
    } else {
        changed
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(",")
    }
}

fn summary_text(summary: &Value) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "experiment {} — engine {}, rules {}, {} rounds",
        summary["experiment"].as_str().unwrap_or_default(),
        summary["engine"].as_str().unwrap_or_default(),
        summary["rules"].as_str().unwrap_or_default(),
        summary["rounds"]
    );
    let _ = writeln!(
        out,
        "{:<24} {:<10} {:<9} {:>6} {:>6} {:>6}  {:<18} stop",
        "run", "status", "policy", "rounds", "cities", "units", "fingerprint"
    );
    for r in summary["runs"].as_array().into_iter().flatten() {
        if r["status"] == "completed" {
            let _ = writeln!(
                out,
                "{:<24} {:<10} {:<9} {:>6} {:>6} {:>6}  {:<18} {}",
                r["id"].as_str().unwrap_or_default(),
                "completed",
                r["policy"].as_str().unwrap_or_default(),
                r["rounds"],
                r["cities"],
                r["units"],
                r["fingerprint"].as_str().unwrap_or_default(),
                r["stop"].as_str().unwrap_or_default()
            );
        } else {
            let _ = writeln!(
                out,
                "{:<24} FAILED     {}",
                r["id"].as_str().unwrap_or_default(),
                r["error"].as_str().unwrap_or_default()
            );
        }
    }
    out
}

/// The order log of a campaign recording, split into rounds. Read from the
/// file as recorded: nothing here replays it.
struct Recorded {
    manifest: tot_record::Manifest,
    /// The checkpoint's order log: three header lines, then `T` order lines
    /// and one `R` line closing each round.
    log: String,
}

impl Recorded {
    fn read(path: &Path) -> Result<Self, String> {
        let text = tot_record::read_limited(path)?;
        let bundle =
            tot_record::Bundle::decode(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        if bundle.manifest.kind != tot_record::Kind::Campaign {
            return Err(format!("{}: not a campaign recording", path.display()));
        }
        let gameplay = bundle
            .gameplay
            .ok_or_else(|| format!("{}: view-only recording has no order log", path.display()))?;
        let log = gameplay
            .split_once("\nlog ")
            .and_then(|(_, rest)| rest.split_once('\n'))
            .map(|(_, log)| log.to_string())
            .filter(|log| log.lines().count() >= 3)
            .ok_or_else(|| format!("{}: checkpoint has no order log", path.display()))?;
        Ok(Self {
            manifest: bundle.manifest,
            log,
        })
    }

    fn lines(&self) -> impl Iterator<Item = &str> {
        self.log.lines().skip(3)
    }

    /// The checksum of the generated world, from the log header.
    fn initial(&self) -> &str {
        self.log
            .lines()
            .nth(2)
            .and_then(|l| l.rsplit_once(" initial "))
            .map_or("", |(_, v)| v)
    }

    fn describe(&self) -> String {
        let m = &self.manifest;
        format!(
            "setup {}, policy {}, rounds {}, stop {}",
            m.setup,
            m.policy,
            m.progress,
            stop_text(m.stop)
        )
    }
}

fn stop_text(stop: tot_record::StopReason) -> String {
    use tot_record::StopReason as S;
    match stop {
        S::TurnLimit => "turn-limit".into(),
        S::DateLimit => "date-limit".into(),
        S::OneCivilizationRemaining(c) => format!("one-civilization {c}"),
        S::NoCivilizationsRemaining => "no-civilizations".into(),
        S::Stopped => "stopped".into(),
        S::Interrupted => "interrupted".into(),
    }
}

/// The civilization of a `T <turn> C <civ> ...` line.
fn order_civ(line: &str) -> Option<&str> {
    line.strip_prefix("T ")?.split(' ').nth(2)
}

/// `totctl experiment compare`: the text and whether the two differ.
fn compare(a_path: &Path, b_path: &Path) -> Result<(String, bool), String> {
    let a = Recorded::read(a_path)?;
    let b = Recorded::read(b_path)?;
    let mut out = String::new();
    let _ = writeln!(out, "compare     : recorded order logs, not replayed");
    let _ = writeln!(out, "a           : {}", a.describe());
    let _ = writeln!(out, "b           : {}", b.describe());
    let declared: Vec<&str> = [
        ("engine", a.manifest.engine != b.manifest.engine),
        ("rules", a.manifest.rules != b.manifest.rules),
        ("setup", a.manifest.setup != b.manifest.setup),
        ("policy", a.manifest.policy != b.manifest.policy),
    ]
    .iter()
    .filter(|(_, differs)| *differs)
    .map(|(name, _)| *name)
    .collect();
    let _ = writeln!(
        out,
        "declared    : {}",
        if declared.is_empty() {
            "same engine, rules, setup and policy".to_string()
        } else {
            format!("differ in {}", declared.join(", "))
        }
    );
    let initial = a.initial() != b.initial();
    if initial {
        let _ = writeln!(
            out,
            "initial     : worlds differ (a {}, b {})",
            a.initial(),
            b.initial()
        );
    }
    let mut left = a.lines();
    let mut right = b.lines();
    let (mut round, mut order, mut orders) = (1u32, 0u32, 0u64);
    loop {
        let (x, y) = (left.next(), right.next());
        if x.is_none() && y.is_none() {
            break;
        }
        let is_order = x.or(y).is_some_and(|l| l.starts_with("T "));
        if is_order {
            order += 1;
        }
        if x == y {
            if is_order {
                orders += 1;
            } else {
                round += 1;
                order = 0;
            }
            continue;
        }
        let is_round_end = |l: Option<&str>| l.is_some_and(|l| l.starts_with("R "));
        if is_round_end(x) && is_round_end(y) {
            let _ = writeln!(
                out,
                "divergence  : round {round}, state at the end of the round (same {order} orders)"
            );
        } else if x.is_none() || y.is_none() {
            let short = if x.is_none() { "a" } else { "b" };
            let _ = writeln!(
                out,
                "divergence  : round {round}, order {order}: {short} has no more orders"
            );
        } else {
            // One side may close the round here while the other still orders.
            if !is_order {
                order += 1;
            }
            let civ = x
                .and_then(order_civ)
                .or_else(|| y.and_then(order_civ))
                .unwrap_or("?");
            let _ = writeln!(
                out,
                "divergence  : round {round}, order {order} of the round, civ {civ}"
            );
        }
        let _ = writeln!(out, "  a         : {}", x.unwrap_or("(log ends)"));
        let _ = writeln!(out, "  b         : {}", y.unwrap_or("(log ends)"));
        return Ok((out, true));
    }
    // A game that ended inside the engine counts rounds that log nothing.
    if initial || a.manifest.progress != b.manifest.progress {
        let _ = writeln!(
            out,
            "divergence  : same orders; {}",
            if initial {
                "the initial worlds differ".to_string()
            } else {
                format!(
                    "a records {} rounds, b {}",
                    a.manifest.progress, b.manifest.progress
                )
            }
        );
        return Ok((out, true));
    }
    let _ = writeln!(
        out,
        "divergence  : none ({} rounds, {orders} orders and every round's state agree)",
        a.manifest.progress
    );
    Ok((out, false))
}

/// What the order log shows about progress and stalling.
struct Activity {
    /// Rounds the engine played (it stops logging once a game is over).
    played: u32,
    /// The last round with an accepted order other than ending the turn.
    last_action: u32,
    rejected: u64,
}

fn activity(recorded: &Recorded) -> Activity {
    let mut seen = Activity {
        played: 0,
        last_action: 0,
        rejected: 0,
    };
    for line in recorded.lines() {
        if line.starts_with("R ") {
            seen.played += 1;
        } else if let Some((_, result)) = line.rsplit_once(" = ") {
            if result.starts_with("rejected ") {
                seen.rejected += 1;
            } else if result != "ended" {
                seen.last_action = seen.played + 1;
            }
        }
    }
    seen
}

/// The batch a folder was written for: `batch.json`, or `summary.json` in
/// folders written before `batch.json` existed.
fn folder_batch(dir: &Path) -> Result<(String, u64, Vec<String>, Vec<Value>), String> {
    let load = |name: &str| -> Result<Option<Value>, String> {
        let path = dir.join(name);
        if !path.exists() {
            return Ok(None);
        }
        serde_json::from_str(&tot_record::read_limited(&path)?)
            .map(Some)
            .map_err(|e| format!("invalid {}: {e}", path.display()))
    };
    let summary = load("summary.json")?;
    let batch = load(BATCH_FILE)?;
    let results = summary
        .as_ref()
        .and_then(|s| s["runs"].as_array().cloned())
        .unwrap_or_default();
    let source = batch.as_ref().or(summary.as_ref()).ok_or_else(|| {
        format!(
            "{} has neither {BATCH_FILE} nor summary.json: not an experiment output folder",
            dir.display()
        )
    })?;
    let ids: Option<Vec<String>> = source["runs"].as_array().and_then(|runs| {
        runs.iter()
            .map(|r| r.as_str().or_else(|| r["id"].as_str()))
            // Ids name files in this folder, so they cannot hold a path.
            .map(|id| {
                id.filter(|id| !id.contains(['/', '\\']))
                    .map(str::to_string)
            })
            .collect()
    });
    match (
        source["experiment"].as_str(),
        source["rounds"].as_u64(),
        ids,
    ) {
        (Some(name), Some(rounds), Some(ids)) => Ok((name.to_string(), rounds, ids, results)),
        _ => Err(format!(
            "{}: batch description lacks experiment, rounds or runs",
            dir.display()
        )),
    }
}

/// `totctl experiment report`: stop, stall and failure facts per run. No
/// objective outcome is claimed: generated worlds declare none.
fn report(dir: &Path, stall_rounds: u32, as_json: bool) -> Result<String, String> {
    let (name, requested, ids, results) = folder_batch(dir)?;
    let runs: Vec<Value> = ids
        .iter()
        .map(|id| {
            let path = dir.join(format!("{id}.totrec"));
            let failure = results
                .iter()
                .find(|r| r["id"] == id.as_str() && r["status"] == "failed")
                .map(|r| r["error"].clone());
            let mut run = json!({"id": id, "objective": "unknown"});
            if path.symlink_metadata().is_err() {
                match failure {
                    Some(error) => {
                        run["status"] = json!("failed");
                        run["error"] = error;
                    }
                    None => run["status"] = json!("unfinished"),
                }
                return run;
            }
            match Recorded::read(&path) {
                Ok(recorded) => {
                    let seen = activity(&recorded);
                    let rounds = recorded.manifest.progress;
                    let idle = seen.played.saturating_sub(seen.last_action);
                    run["status"] = json!("completed");
                    run["rounds"] = json!(rounds);
                    run["stop"] = json!(stop_text(recorded.manifest.stop));
                    run["rounds_played"] = json!(seen.played);
                    run["last_action_round"] = json!(seen.last_action);
                    run["idle_rounds"] = json!(idle);
                    run["stalled"] = json!(idle >= stall_rounds);
                    run["halted"] = json!(seen.played < rounds);
                    run["rejected_orders"] = json!(seen.rejected);
                }
                Err(error) => {
                    run["status"] = json!("unreadable");
                    run["error"] = json!(error);
                }
            }
            run
        })
        .collect();
    if as_json {
        let value = json!({
            "format": REPORT_FORMAT,
            "experiment": name,
            "rounds": requested,
            "stall_rounds": stall_rounds,
            "runs": runs,
        });
        return serde_json::to_string_pretty(&value)
            .map(|t| t + "\n")
            .map_err(|e| e.to_string());
    }
    let mut out = String::new();
    let _ = writeln!(
        out,
        "experiment {name} — {requested} rounds, stalled after {stall_rounds} idle rounds; \
         read from the recordings, not replayed"
    );
    let _ = writeln!(
        out,
        "{:<24} {:<11} {:>6} {:>6} {:>5} {:>8}  {:<8} {:<9} stop",
        "run", "status", "rounds", "played", "idle", "rejected", "stalled", "objective"
    );
    for r in &runs {
        let id = r["id"].as_str().unwrap_or_default();
        let status = r["status"].as_str().unwrap_or_default();
        // `Value` ignores a column width, so take the number out of it.
        let number = |key: &str| r[key].as_u64().unwrap_or_default();
        if status == "completed" {
            let _ = writeln!(
                out,
                "{id:<24} {status:<11} {:>6} {:>6} {:>5} {:>8}  {:<8} unknown   {}",
                number("rounds"),
                number("rounds_played"),
                number("idle_rounds"),
                number("rejected_orders"),
                if r["stalled"] == true { "yes" } else { "no" },
                r["stop"].as_str().unwrap_or_default()
            );
        } else {
            let error = r["error"].as_str().unwrap_or_default();
            let _ = writeln!(out, "{id:<24} {status:<11} {error}");
        }
    }
    Ok(out)
}

/// `totctl experiment check|run|resume|compare|report`.
pub(crate) fn cmd_experiment(args: &[String]) -> std::process::ExitCode {
    use std::process::ExitCode;
    let usage = "usage: totctl experiment check <manifest.json>\n       \
                 totctl experiment run <manifest.json> --out <new-folder>\n       \
                 totctl experiment resume <manifest.json> --out <folder>\n       \
                 totctl experiment compare <a.totrec> <b.totrec>\n       \
                 totctl experiment report <folder> [--json] [--stall-rounds N]";
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    // Text to print and the exit code it goes with.
    let result: Result<(String, u8), String> = match args.as_slice() {
        ["check", manifest] => plan(Path::new(manifest)).map(|p| (p.describe(), 0)),
        ["run", manifest, "--out", out] => plan(Path::new(manifest))
            .and_then(|p| p.run(Path::new(out)))
            .map(|text| (text, 0)),
        ["resume", manifest, "--out", out] => plan(Path::new(manifest))
            .and_then(|p| p.resume(Path::new(out)))
            .map(|(text, complete)| (text, u8::from(!complete))),
        // Like `diff`: 0 same, 1 different, 2 could not compare.
        ["compare", a, b] => match compare(Path::new(a), Path::new(b)) {
            Ok((text, differs)) => Ok((text, u8::from(differs))),
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(2);
            }
        },
        ["report", folder, options @ ..] => report_options(options)
            .ok_or_else(|| usage.to_string())
            .and_then(|(stall, as_json)| report(Path::new(folder), stall, as_json))
            .map(|text| (text, 0)),
        _ => Err(usage.into()),
    };
    match result {
        Ok((text, code)) => {
            print!("{text}");
            ExitCode::from(code)
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn report_options(mut options: &[&str]) -> Option<(u32, bool)> {
    let (mut stall, mut as_json) = (STALL_ROUNDS, false);
    loop {
        match options {
            [] => return Some((stall, as_json)),
            ["--json", rest @ ..] => {
                as_json = true;
                options = rest;
            }
            ["--stall-rounds", n, rest @ ..] => {
                stall = n.parse().ok().filter(|&n| n > 0)?;
                options = rest;
            }
            _ => return None,
        }
    }
}
