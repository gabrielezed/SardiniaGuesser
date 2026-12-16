use std::collections::{BTreeMap, BTreeSet};

use rand::{SeedableRng, rngs::StdRng, seq::SliceRandom};

use crate::{
    answer::normalize_answer,
    classic::{GameConfig, GameError},
    geography::{GeographicDataset, MunicipalityId},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BorderQuestion {
    pub origin: MunicipalityId,
    pub number: usize,
    pub total: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BorderAnswer {
    Correct,
    WrongMunicipality,
    WrongName,
    AlreadyFound,
}

pub struct BordersSession<'a> {
    atlas: &'a GeographicDataset,
    graph: BTreeMap<MunicipalityId, BTreeSet<MunicipalityId>>,
    remaining: Vec<MunicipalityId>,
    question: Option<BorderQuestion>,
    selected: Option<MunicipalityId>,
    found: BTreeSet<MunicipalityId>,
    revealed: bool,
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
            selected: None,
            found: BTreeSet::new(),
            revealed: false,
        }
    }

    pub fn start(&mut self, config: &GameConfig, seed: u64) -> Result<(), GameError> {
        if self.question.is_some() {
            return Err(GameError::InvalidTransition);
        }
        let mut pool = self.atlas.pool(config)?;
        pool.retain(|id| self.graph.contains_key(id));
        if pool.is_empty() {
            return Err(GameError::EmptyPool);
        }
        pool.shuffle(&mut StdRng::seed_from_u64(seed));
        let total = pool.len();
        self.remaining = pool;
        self.next(1, total);
        Ok(())
    }

    pub fn question(&self) -> Option<BorderQuestion> {
        self.question
    }

    pub fn selected(&self) -> Option<MunicipalityId> {
        self.selected
    }

    pub fn found(&self) -> &BTreeSet<MunicipalityId> {
        &self.found
    }

    pub fn target_count(&self) -> usize {
        self.question
            .map_or(0, |question| self.graph[&question.origin].len())
    }

    pub fn finished(&self) -> bool {
        self.question.is_some() && (self.revealed || self.found.len() == self.target_count())
    }

    pub fn missing_revealed(&self) -> Vec<MunicipalityId> {
        match self.question.filter(|_| self.revealed) {
            Some(question) => self.graph[&question.origin]
                .difference(&self.found)
                .copied()
                .collect(),
            None => Vec::new(),
        }
    }

    pub fn select(
        &mut self,
        question: BorderQuestion,
        id: MunicipalityId,
    ) -> Result<(), GameError> {
        if self.question != Some(question)
            || self.finished()
            || id == question.origin
            || self.atlas.municipality(id).is_none()
        {
            return Err(GameError::InvalidTransition);
        }
        self.selected = Some(id);
        Ok(())
    }

    pub fn submit(
        &mut self,
        question: BorderQuestion,
        input: &str,
    ) -> Result<BorderAnswer, GameError> {
        let id = self
            .selected
            .filter(|_| self.question == Some(question) && !self.finished())
            .ok_or(GameError::InvalidTransition)?;
        let answer = normalize_answer(input);
        if answer.is_empty() {
            return Err(GameError::EmptyAnswer);
        }
        if self.found.contains(&id) {
            return Ok(BorderAnswer::AlreadyFound);
        }
        if !self.graph[&question.origin].contains(&id) {
            return Ok(BorderAnswer::WrongMunicipality);
        }
        let municipality = self
            .atlas
            .municipality(id)
            .expect("selection exists in the atlas");
        if answer != normalize_answer(&municipality.name) {
            return Ok(BorderAnswer::WrongName);
        }
        self.found.insert(id);
        self.selected = None;
        Ok(BorderAnswer::Correct)
    }

    pub fn reveal(&mut self, question: BorderQuestion) -> Result<(), GameError> {
        if self.question != Some(question) || self.finished() {
            return Err(GameError::InvalidTransition);
        }
        self.revealed = true;
        self.selected = None;
        Ok(())
    }

    pub fn advance(&mut self, question: BorderQuestion) -> Result<(), GameError> {
        if self.question != Some(question) || !self.finished() {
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
        self.selected = None;
        self.found.clear();
        self.revealed = false;
    }
}
