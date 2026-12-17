use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub enum Mode {
    Classic,
    Historical,
    Subregions,
    Borders,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub struct Scope {
    pub mode: Mode,
    pub historical: bool,
    pub areas: BTreeSet<u32>,
}
impl Scope {
    pub fn new(mode: Mode) -> Self {
        Self {
            mode,
            historical: matches!(mode, Mode::Historical | Mode::Subregions),
            areas: BTreeSet::new(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub struct RecordKey {
    pub scope: Scope,
    pub dataset: String,
    pub rules: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub struct Target {
    pub origin: Option<u32>,
    pub id: u32,
}

// Store first attempts in order. All displayed totals derive from this single ledger.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Game {
    pub id: String,
    pub key: RecordKey,
    pub review: bool,
    pub date: String,
    pub millis: u64,
    pub answers: Vec<(Target, bool)>,
}
#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub struct Score {
    pub evaluated: usize,
    pub correct: usize,
    pub streak: usize,
    pub best: usize,
}
impl Score {
    pub fn points(self) -> usize {
        self.correct * 100
    }
    pub fn accuracy(self) -> f64 {
        100. * self.correct as f64 / self.evaluated.max(1) as f64
    }
}
impl Game {
    pub fn score(&self) -> Score {
        let mut s = Score::default();
        for &(_, hit) in &self.answers {
            s.evaluated += 1;
            s.correct += usize::from(hit);
            s.streak = if hit { s.streak + 1 } else { 0 };
            s.best = s.best.max(s.streak);
        }
        s
    }
    pub fn errors(&self) -> BTreeSet<Target> {
        self.answers
            .iter()
            .filter_map(|&(t, ok)| (!ok).then_some(t))
            .collect()
    }
    pub(crate) fn record(&mut self, t: Target, hit: bool) -> bool {
        // Retries are consecutive within a prompt. The same neighbour at another origin is distinct.
        if self.answers.last().is_some_and(|(last, _)| *last == t) {
            return false;
        }
        self.answers.push((t, hit));
        true
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Best {
    pub points: usize,
    pub accuracy: f64,
    pub time: u64,
    pub perfect: Option<u64>,
    pub streak: usize,
}
impl Best {
    fn update(&mut self, g: &Game) -> bool {
        let s = g.score();
        let better =
            s.accuracy() > self.accuracy || (s.accuracy() == self.accuracy && g.millis < self.time);
        let changed = better || s.points() > self.points || s.best > self.streak;
        if better {
            self.accuracy = s.accuracy();
            self.time = g.millis;
        }
        self.points = self.points.max(s.points());
        self.streak = self.streak.max(s.best);
        if s.correct == s.evaluated {
            self.perfect = Some(self.perfect.unwrap_or(u64::MAX).min(g.millis));
        }
        changed
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub sound: bool,
    pub volume: u8,
    pub motion: bool,
    pub tutorial_seen: bool,
    pub language: Option<String>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            sound: true,
            volume: 45,
            motion: true,
            tutorial_seen: false,
            language: None,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    schema: u32,
    #[serde(default)]
    pub settings: Settings,
    pub games: Vec<Game>,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            schema: 1,
            settings: Settings::default(),
            games: vec![],
        }
    }
}
impl Profile {
    pub fn decode(raw: &str) -> Option<Self> {
        let p: Self = serde_json::from_str(raw).ok()?;
        p.valid().then_some(p)
    }
    pub(crate) fn valid(&self) -> bool {
        let mut ids = BTreeSet::new();
        self.schema == 1
            && self.settings.volume <= 100
            && self.games.iter().all(|g| {
                !g.answers.is_empty()
                    && !g.id.is_empty()
                    && ids.insert(&g.id)
                    && g.answers.iter().map(|a| a.0).collect::<BTreeSet<_>>().len()
                        == g.answers.len()
            })
    }
    pub fn encode(&self) -> String {
        serde_json::to_string(self).expect("serializable profile")
    }
    pub fn records(&self) -> BTreeMap<&RecordKey, Best> {
        let mut records = BTreeMap::new();
        for g in self.games.iter().filter(|g| !g.review) {
            records
                .entry(&g.key)
                .or_insert(Best {
                    time: u64::MAX,
                    ..Best::default()
                })
                .update(g);
        }
        records
    }
    pub fn add(&mut self, g: Game) -> bool {
        if g.answers.is_empty() || self.games.iter().any(|old| old.id == g.id) {
            return false;
        }
        let record = !g.review && self.records().get_mut(&g.key).is_none_or(|b| b.update(&g));
        self.games.push(g);
        record
    }
    pub fn recognized(&self, regions: bool, dataset: &str) -> BTreeSet<u32> {
        self.games
            .iter()
            .filter(|g| {
                g.key.dataset == dataset && (g.key.scope.mode == Mode::Subregions) == regions
            })
            .flat_map(|g| &g.answers)
            .filter_map(|(t, ok)| ok.then_some(t.id))
            .collect()
    }
}
