use std::collections::{BTreeMap, BTreeSet};

use rand::{SeedableRng, rngs::StdRng, seq::SliceRandom};

use crate::{
    classic::{AnswerResult, GameConfig, GameError},
    geography::{GeographicDataset, MunicipalityId},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BorderQuestion {
    pub origin: MunicipalityId,
    pub number: usize,
    pub total: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BorderPrompt {
    pub question: BorderQuestion,
    pub municipality: MunicipalityId,
    attempt: usize,
}

pub struct BordersSession<'a> {
    atlas: &'a GeographicDataset,
    graph: BTreeMap<MunicipalityId, BTreeSet<MunicipalityId>>,
    remaining: Vec<MunicipalityId>,
    question: Option<BorderQuestion>,
    targets: Vec<MunicipalityId>,
    attempt: usize,
    result: Option<AnswerResult<MunicipalityId>>,
    found: BTreeSet<MunicipalityId>,
    review: Option<BTreeSet<crate::progress::Target>>,
    rng: StdRng,
}

impl<'a> BordersSession<'a> {
    pub fn new(atlas: &'a GeographicDataset) -> Self {
        Self {
            atlas,
            graph: atlas
                .adjacency
                .as_ref()
                .map_or_else(BTreeMap::new, |graph| graph.index()),
            remaining: Vec::new(),
            question: None,
            targets: Vec::new(),
            attempt: 0,
            result: None,
            found: BTreeSet::new(),
            review: None,
            rng: StdRng::seed_from_u64(0),
        }
    }

    pub fn origin_pool(&self, config: &GameConfig) -> Result<Vec<MunicipalityId>, GameError> {
        let mut pool = self.atlas.pool(config)?;
        self.retain_origins(&mut pool);
        Ok(pool)
    }

    pub fn start(&mut self, config: &GameConfig, seed: u64) -> Result<(), GameError> {
        if self.question.is_some() {
            return Err(GameError::InvalidTransition);
        }
        self.start_origins(self.origin_pool(config)?, seed, None)
            .map(|_| ())
    }

    pub(crate) fn retain_origins(&self, pool: &mut Vec<MunicipalityId>) {
        pool.retain(|id| self.graph.contains_key(id));
    }

    fn requested(&self, origin: MunicipalityId) -> Vec<MunicipalityId> {
        self.graph[&origin]
            .iter()
            .copied()
            .filter(|id| {
                self.review.as_ref().is_none_or(|set| {
                    set.contains(&crate::progress::Target {
                        origin: Some(origin.0),
                        id: id.0,
                    })
                })
            })
            .collect()
    }
    pub(crate) fn start_origins(
        &mut self,
        mut pool: Vec<MunicipalityId>,
        seed: u64,
        review: Option<&BTreeSet<crate::progress::Target>>,
    ) -> Result<usize, GameError> {
        self.review = review.cloned();
        pool.retain(|id| !self.requested(*id).is_empty());
        let count = pool.iter().map(|id| self.requested(*id).len()).sum();
        if pool.is_empty() {
            return Err(GameError::EmptyPool);
        }
        self.rng = StdRng::seed_from_u64(seed);
        pool.shuffle(&mut self.rng);
        let total = pool.len();
        self.remaining = pool;
        self.next(1, total);
        Ok(count)
    }

    pub fn question(&self) -> Option<BorderQuestion> {
        self.question
    }

    pub fn prompt(&self) -> Option<BorderPrompt> {
        Some(BorderPrompt {
            question: self.question?,
            municipality: *self.targets.last()?,
            attempt: self.attempt,
        })
    }

    pub fn result(&self) -> Option<AnswerResult<MunicipalityId>> {
        self.result
    }

    pub fn found(&self) -> &BTreeSet<MunicipalityId> {
        &self.found
    }

    pub fn neighbours(&self) -> Option<&BTreeSet<MunicipalityId>> {
        self.question.map(|question| &self.graph[&question.origin])
    }

    pub fn submit(
        &mut self,
        prompt: BorderPrompt,
        selected: MunicipalityId,
    ) -> Result<(), GameError> {
        if self.prompt() != Some(prompt) || self.result.is_some() {
            return Err(GameError::InvalidTransition);
        }
        if !self.graph[&prompt.question.origin].contains(&selected)
            || self.found.contains(&selected)
        {
            return Err(GameError::InvalidSelection);
        }
        let correct = selected == prompt.municipality;
        if correct {
            self.found.insert(selected);
        }
        self.result = Some(AnswerResult { selected, correct });
        Ok(())
    }

    pub fn continue_prompt(&mut self, prompt: BorderPrompt) -> Result<(), GameError> {
        if self.prompt() != Some(prompt) || self.result.is_none() {
            return Err(GameError::InvalidTransition);
        }
        if self.result.take().is_some_and(|result| result.correct) {
            self.targets.pop();
        }
        self.attempt += 1;
        Ok(())
    }

    pub fn advance(&mut self, question: BorderQuestion) -> Result<(), GameError> {
        if self.question != Some(question) || !self.targets.is_empty() {
            return Err(GameError::InvalidTransition);
        }
        self.next(question.number + 1, question.total);
        Ok(())
    }

    fn next(&mut self, number: usize, total: usize) {
        self.question = self.remaining.pop().map(|origin| BorderQuestion {
            origin,
            number,
            total,
        });
        self.targets = self
            .question
            .map(|q| self.requested(q.origin))
            .unwrap_or_default();
        self.targets.shuffle(&mut self.rng);
        self.found.clear();
        self.result = None;
        self.attempt += 1;
    }
}
