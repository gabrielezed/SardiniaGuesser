use crate::{
    borders::BordersSession,
    classic::{ClassicSession, GameConfig, GameError, GamePhase},
    geography::{GeographicDataset, GeographicGroupId, MunicipalityId},
    historical::{HistoricalDataset, HistoricalRegionId},
    progress::{Game, Mode, RecordKey, Scope, Target},
    subregions::{RegionPhase, SubregionsSession},
};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub struct Maps<'a> {
    pub atlas: &'a GeographicDataset,
    pub history: &'a HistoricalDataset,
}
impl Maps<'_> {
    pub fn version(self) -> String {
        format!(
            "{} / {}",
            self.atlas.provenance.reference_date, self.history.version
        )
    }
    pub fn pool(self, scope: &Scope) -> Result<Vec<MunicipalityId>, GameError> {
        let mut ids = if scope.historical {
            self.history
                .union_members(
                    &scope
                        .areas
                        .iter()
                        .copied()
                        .map(HistoricalRegionId)
                        .collect::<Vec<_>>(),
                )
                .into_iter()
                .collect()
        } else {
            self.atlas.pool(&GameConfig {
                groups: scope.areas.iter().copied().map(GeographicGroupId).collect(),
            })?
        };
        if scope.mode == Mode::Borders {
            let graph = BordersSession::new(self.atlas);
            graph.retain_origins(&mut ids);
        }
        Ok(ids)
    }
}

enum Engine<'a> {
    Towns(ClassicSession<'a>),
    Regions(SubregionsSession<'a>),
    Borders(Box<BordersSession<'a>>),
}
pub struct Run<'a> {
    engine: Engine<'a>,
    pub game: Game,
    pub total: usize,
    turn: usize,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Prompt {
    pub target: Target,
    pub turn: usize,
    pub result: Option<(u32, bool)>,
    pub retry: bool,
}
impl<'a> Run<'a> {
    pub fn start(
        maps: Maps<'a>,
        scope: Scope,
        seed: u64,
        review: Option<&BTreeSet<Target>>,
    ) -> Result<Self, GameError> {
        let (engine, total) = match scope.mode {
            Mode::Classic | Mode::Historical => {
                let mut s = ClassicSession::new(maps.atlas);
                s.prepare(maps.pool(&scope)?, seed)?;
                s.remaining.retain(|id| {
                    review.is_none_or(|set| {
                        set.contains(&Target {
                            origin: None,
                            id: id.0,
                        })
                    })
                });
                let total = s.remaining.len();
                s.next_question();
                (Engine::Towns(s), total)
            }
            Mode::Subregions => {
                let mut s = SubregionsSession::new(maps.history);
                s.prepare(seed)?;
                s.remaining.retain(|id| {
                    review.is_none_or(|set| {
                        set.contains(&Target {
                            origin: None,
                            id: id.0,
                        })
                    })
                });
                let total = s.remaining.len();
                s.next();
                (Engine::Regions(s), total)
            }
            Mode::Borders => {
                let mut s = BordersSession::new(maps.atlas);
                let total = s.start_origins(maps.pool(&scope)?, seed, review)?;
                (Engine::Borders(Box::new(s)), total)
            }
        };
        if total == 0 {
            return Err(GameError::EmptyPool);
        }
        Ok(Self {
            engine,
            total,
            turn: 0,
            game: Game {
                id: format!("{seed:016x}"),
                key: RecordKey {
                    scope,
                    dataset: maps.version(),
                    rules: 1,
                },
                review: review.is_some(),
                date: String::new(),
                millis: 0,
                answers: vec![],
            },
        })
    }
    pub fn prompt(&self) -> Option<Prompt> {
        let (origin, id, result) = match &self.engine {
            Engine::Towns(s) => match s.phase() {
                GamePhase::AwaitingAnswer(q) => (None, q.municipality.0, None),
                GamePhase::AnswerEvaluated(q, a) => {
                    (None, q.municipality.0, Some((a.selected.0, a.correct)))
                }
                _ => return None,
            },
            Engine::Regions(s) => match s.phase() {
                RegionPhase::AwaitingAnswer(q) => (None, q.region.0, None),
                RegionPhase::Evaluated(q, a) => (None, q.region.0, Some((a.selected.0, a.correct))),
                _ => return None,
            },
            Engine::Borders(s) => {
                let p = s.prompt()?;
                (
                    Some(p.question.origin.0),
                    p.municipality.0,
                    s.result().map(|a| (a.selected.0, a.correct)),
                )
            }
        };
        let target = Target { origin, id };
        let retry =
            self.game.answers.last() == Some(&(target, false)) && result.is_none_or(|a| a.1);
        Some(Prompt {
            target,
            turn: self.turn,
            result,
            retry,
        })
    }
    pub fn choices(&self) -> (BTreeSet<MunicipalityId>, BTreeSet<MunicipalityId>) {
        match &self.engine {
            Engine::Towns(s) => (s.active_pool().clone(), BTreeSet::new()),
            Engine::Borders(s) => (
                s.neighbours().cloned().unwrap_or_default(),
                s.found().clone(),
            ),
            Engine::Regions(_) => Default::default(),
        }
    }
    pub fn submit(&mut self, p: Prompt, id: u32) -> Result<bool, GameError> {
        if self.prompt() != Some(p) || p.result.is_some() {
            return Err(GameError::InvalidTransition);
        }
        match &mut self.engine {
            Engine::Towns(s) => {
                if let GamePhase::AwaitingAnswer(q) = s.phase() {
                    s.submit(q, MunicipalityId(id))?
                }
            }
            Engine::Regions(s) => {
                if let RegionPhase::AwaitingAnswer(q) = s.phase() {
                    s.submit(q, HistoricalRegionId(id))?
                }
            }
            Engine::Borders(s) => s.submit(s.prompt().unwrap(), MunicipalityId(id))?,
        }
        let hit = self.prompt().unwrap().result.unwrap().1;
        self.game.record(p.target, hit);
        Ok(hit)
    }
    pub fn advance(&mut self, p: Prompt) -> Result<(), GameError> {
        if self.prompt() != Some(p) || p.result.is_none() {
            return Err(GameError::InvalidTransition);
        }
        match &mut self.engine {
            Engine::Towns(s) => {
                if let GamePhase::AnswerEvaluated(q, _) = s.phase() {
                    s.advance(q)?
                }
            }
            Engine::Regions(s) => {
                if let RegionPhase::Evaluated(q, _) = s.phase() {
                    s.advance(q)?
                }
            }
            Engine::Borders(s) => {
                let q = s.prompt().unwrap();
                s.continue_prompt(q)?;
                if s.prompt().is_none() {
                    s.advance(q.question)?;
                }
            }
        }
        self.turn += 1;
        Ok(())
    }
}
