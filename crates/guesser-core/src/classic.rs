use rand::{SeedableRng, rngs::StdRng, seq::SliceRandom};
use unicode_normalization::UnicodeNormalization;

use crate::geography::{GeographicDataset, GeographicGroupId, MunicipalityId};

#[derive(Clone, Debug, Default)]
pub struct GameConfig {
    pub groups: Vec<GeographicGroupId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Question {
    pub municipality: MunicipalityId,
    pub number: usize,
    pub total: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnswerResult<'a> {
    pub correct: bool,
    pub official_name: &'a str,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SessionSummary {
    pub correct: usize,
    pub evaluated: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GamePhase<'a> {
    Configuration,
    AwaitingAnswer(Question),
    AnswerEvaluated(Question, AnswerResult<'a>),
    Completed(SessionSummary),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameError {
    EmptyPool,
    UnknownGroup(GeographicGroupId),
    EmptyAnswer,
    InvalidTransition,
}

pub struct ClassicSession<'a> {
    atlas: &'a GeographicDataset,
    phase: GamePhase<'a>,
    remaining: Vec<MunicipalityId>,
    summary: SessionSummary,
}

impl<'a> ClassicSession<'a> {
    pub fn new(atlas: &'a GeographicDataset) -> Self {
        Self {
            atlas,
            phase: GamePhase::Configuration,
            remaining: Vec::new(),
            summary: SessionSummary::default(),
        }
    }

    pub fn phase(&self) -> GamePhase<'a> {
        self.phase
    }

    pub fn start(&mut self, config: &GameConfig, seed: u64) -> Result<(), GameError> {
        if !matches!(
            self.phase,
            GamePhase::Configuration | GamePhase::Completed(_)
        ) {
            return Err(GameError::InvalidTransition);
        }
        for id in &config.groups {
            if self.atlas.group(*id).is_none() {
                return Err(GameError::UnknownGroup(*id));
            }
        }
        let mut pool: Vec<_> = self
            .atlas
            .union_members(&config.groups)
            .into_iter()
            .map(|municipality| municipality.id)
            .collect();
        if pool.is_empty() {
            return Err(GameError::EmptyPool);
        }
        pool.shuffle(&mut StdRng::seed_from_u64(seed));
        self.remaining = pool;
        self.summary = SessionSummary::default();
        self.next_question();
        Ok(())
    }

    pub fn submit(&mut self, question: Question, input: &str) -> Result<(), GameError> {
        if self.phase != GamePhase::AwaitingAnswer(question) {
            return Err(GameError::InvalidTransition);
        }
        let answer = normalize_answer(input);
        if answer.is_empty() {
            return Err(GameError::EmptyAnswer);
        }
        let official_name = &self
            .atlas
            .municipality(question.municipality)
            .expect("questions come from the atlas")
            .name;
        let correct = answer == normalize_answer(official_name);
        self.summary.evaluated += 1;
        self.summary.correct += usize::from(correct);
        self.phase = GamePhase::AnswerEvaluated(
            question,
            AnswerResult {
                correct,
                official_name,
            },
        );
        Ok(())
    }

    pub fn advance(&mut self, question: Question) -> Result<(), GameError> {
        if !matches!(self.phase, GamePhase::AnswerEvaluated(current, _) if current == question) {
            return Err(GameError::InvalidTransition);
        }
        self.next_question();
        Ok(())
    }

    pub fn configure(&mut self) {
        *self = Self::new(self.atlas);
    }

    fn next_question(&mut self) {
        let total = self.summary.evaluated + self.remaining.len();
        self.phase = match self.remaining.pop() {
            Some(municipality) => GamePhase::AwaitingAnswer(Question {
                municipality,
                number: self.summary.evaluated + 1,
                total,
            }),
            None => GamePhase::Completed(self.summary),
        };
    }
}

fn normalize_answer(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .flat_map(|ch| match ch {
            '\u{2019}' | '\u{02bc}' => '\''.to_lowercase(),
            ch => ch.to_lowercase(),
        })
        .nfc()
        .collect()
}
