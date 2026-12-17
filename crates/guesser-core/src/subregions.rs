use rand::{SeedableRng, rngs::StdRng, seq::SliceRandom};

use crate::{
    classic::{AnswerResult, GameError, SessionSummary},
    historical::{HistoricalDataset, HistoricalRegionId},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RegionQuestion {
    pub region: HistoricalRegionId,
    pub number: usize,
    pub total: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegionPhase {
    Configuration,
    AwaitingAnswer(RegionQuestion),
    Evaluated(RegionQuestion, AnswerResult<HistoricalRegionId>),
    Completed(SessionSummary),
}

pub struct SubregionsSession<'a> {
    geography: &'a HistoricalDataset,
    phase: RegionPhase,
    pub(crate) remaining: Vec<HistoricalRegionId>,
    summary: SessionSummary,
}

impl<'a> SubregionsSession<'a> {
    pub fn new(geography: &'a HistoricalDataset) -> Self {
        Self {
            geography,
            phase: RegionPhase::Configuration,
            remaining: Vec::new(),
            summary: SessionSummary::default(),
        }
    }

    pub fn phase(&self) -> RegionPhase {
        self.phase
    }

    pub fn start(&mut self, seed: u64) -> Result<(), GameError> {
        self.prepare(seed)?;
        self.next();
        Ok(())
    }
    pub(crate) fn prepare(&mut self, seed: u64) -> Result<(), GameError> {
        if !matches!(
            self.phase,
            RegionPhase::Configuration | RegionPhase::Completed(_)
        ) {
            return Err(GameError::InvalidTransition);
        }
        let mut pool: Vec<_> = self
            .geography
            .approved_regions()
            .map(|region| region.id)
            .filter(|id| self.geography.geometry(*id).is_some())
            .collect();
        if pool.is_empty() {
            return Err(GameError::EmptyPool);
        }
        pool.shuffle(&mut StdRng::seed_from_u64(seed));
        self.remaining = pool;
        self.summary = SessionSummary::default();
        Ok(())
    }

    pub fn submit(
        &mut self,
        question: RegionQuestion,
        selected: HistoricalRegionId,
    ) -> Result<(), GameError> {
        if self.phase != RegionPhase::AwaitingAnswer(question) {
            return Err(GameError::InvalidTransition);
        }
        if !self
            .geography
            .approved_regions()
            .any(|region| region.id == selected)
            || self.geography.geometry(selected).is_none()
        {
            return Err(GameError::InvalidSelection);
        }
        let correct = question.region == selected;
        self.summary.evaluated += 1;
        self.summary.correct += usize::from(correct);
        self.phase = RegionPhase::Evaluated(question, AnswerResult { selected, correct });
        Ok(())
    }

    pub fn advance(&mut self, question: RegionQuestion) -> Result<(), GameError> {
        if !matches!(self.phase, RegionPhase::Evaluated(current, _) if current == question) {
            return Err(GameError::InvalidTransition);
        }
        self.next();
        Ok(())
    }

    pub(crate) fn next(&mut self) {
        let total = self.summary.evaluated + self.remaining.len();
        self.phase = match self.remaining.pop() {
            Some(region) => RegionPhase::AwaitingAnswer(RegionQuestion {
                region,
                number: self.summary.evaluated + 1,
                total,
            }),
            None => RegionPhase::Completed(self.summary),
        };
    }
}
