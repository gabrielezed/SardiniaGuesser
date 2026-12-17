//! Derived views only. Replaying a profile also recovers past unlocks after a miss.
use crate::{play::Maps, progress::*};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Unseen,
    Review,
    Recognized,
    Mastered,
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Practice {
    pub attempts: usize,
    pub hits: usize,
    pub last: Option<bool>,
    pub sessions: usize,
}
impl Practice {
    pub fn level(self) -> Level {
        match self.last {
            None => Level::Unseen,
            Some(false) => Level::Review,
            Some(true) if self.sessions >= 3 => Level::Mastered,
            Some(true) => Level::Recognized,
        }
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Coverage {
    pub total: usize,
    pub seen: usize,
    pub ever: usize,
    pub recognized: usize,
    pub mastered: usize,
}
impl Coverage {
    pub fn level(self) -> Level {
        if self.seen == 0 {
            Level::Unseen
        } else if self.mastered == self.total {
            Level::Mastered
        } else if self.recognized == self.total {
            Level::Recognized
        } else {
            Level::Review
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Goal {
    Towns(usize),
    Regions(usize),
    Completed,
    Perfect,
    Streak(usize),
    Pairs(usize),
    Area {
        historical: bool,
        id: u32,
        master: bool,
    },
}
#[derive(Default, Debug)]
pub struct Milestone {
    pub current: usize,
    pub total: usize,
    // Some("") is an earned goal without a known date.
    pub unlocked: Option<String>,
}
impl Milestone {
    fn update(&mut self, n: usize, date: &str) {
        self.current = n.min(self.total);
        if self.current == self.total && self.unlocked.is_none() {
            self.unlocked = Some(date.into());
        }
    }
}
#[derive(Default)]
pub struct Learning {
    pub towns: BTreeMap<u32, Practice>,
    pub regions: BTreeMap<u32, Practice>,
    pub areas: BTreeMap<(bool, u32), Coverage>,
    pub goals: BTreeMap<Goal, Milestone>,
}
impl Learning {
    pub fn earned(&self) -> usize {
        self.goals.values().filter(|g| g.unlocked.is_some()).count()
    }
    pub fn review(&self, maps: Maps, scope: &Scope) -> BTreeSet<Target> {
        let mut errors = BTreeSet::new();
        let mut check = |id, p: Practice| {
            if p.level() == Level::Review {
                errors.insert(Target { origin: None, id });
            }
        };
        if scope.mode == Mode::Subregions {
            for (&id, &p) in &self.regions {
                check(id, p)
            }
        } else if let Ok(pool) = maps.pool(scope) {
            for id in pool {
                check(id.0, self.towns[&id.0])
            }
        }
        errors
    }
    pub fn derive(maps: Maps, profile: &Profile) -> Self {
        use Goal::*;
        let mut out = Self::default();
        let mut membership = BTreeMap::new();
        for town in maps.atlas.municipalities() {
            out.towns.insert(town.id.0, Practice::default());
            membership.insert(town.id.0, vec![(false, town.administrative_group.0)]);
        }
        for region in maps.history.approved_regions() {
            out.regions.insert(region.id.0, Practice::default());
        }
        for link in &maps.history.memberships {
            membership
                .get_mut(&link.municipality.0)
                .unwrap()
                .push((true, link.region.0));
        }
        for &key in membership.values().flatten() {
            out.areas.entry(key).or_default().total += 1;
        }
        let edges: BTreeSet<_> = maps
            .atlas
            .adjacency
            .iter()
            .flat_map(|a| a.edges())
            .map(|[a, b]| (a.0.min(b.0), a.0.max(b.0)))
            .collect();
        let mut add = |goal, total| {
            if total > 0 {
                out.goals.insert(
                    goal,
                    Milestone {
                        total,
                        ..Default::default()
                    },
                );
            }
        };
        for n in [10, 25, 50, 100, 200, out.towns.len()] {
            add(Towns(n), n)
        }
        for n in [10, 20, out.regions.len()] {
            add(Regions(n), n)
        }
        for n in [25, 100, 250, edges.len()] {
            add(Pairs(n), n)
        }
        for n in [10, 25] {
            add(Streak(n), n)
        }
        add(Completed, 1);
        add(Perfect, 1);
        for (&(historical, id), a) in &out.areas {
            for master in [false, true] {
                add(
                    Area {
                        historical,
                        id,
                        master,
                    },
                    a.total,
                )
            }
        }
        let mut pairs = BTreeSet::new();
        let mut best = 0;
        let mut counts = [0usize; 2];
        let version = maps.version();
        for game in &profile.games {
            let date = &game.date;
            let score = game.score();
            best = best.max(score.best);
            if game.key.dataset == version {
                let regions = game.key.scope.mode == Mode::Subregions;
                let mut credited = BTreeSet::new();
                for &(Target { id, origin }, hit) in &game.answers {
                    let Some(p) = (if regions {
                        &mut out.regions
                    } else {
                        &mut out.towns
                    })
                    .get_mut(&id) else {
                        continue;
                    };
                    let old = p.level();
                    p.attempts += 1;
                    p.last = Some(hit);
                    if hit {
                        counts[regions as usize] += usize::from(p.hits == 0);
                        p.hits += 1;
                        p.sessions += usize::from(credited.insert(id));
                        if game.key.scope.mode == Mode::Borders
                            && let Some(a) = origin
                        {
                            let edge = (id.min(a), id.max(a));
                            if edges.contains(&edge) {
                                pairs.insert(edge);
                            }
                        }
                    }
                    if !regions && old != p.level() {
                        for &(historical, id) in &membership[&id] {
                            let area = out.areas.get_mut(&(historical, id)).unwrap();
                            area.ever += usize::from(hit && p.hits == 1);
                            area.seen += usize::from(old == Level::Unseen);
                            area.recognized = area.recognized
                                - usize::from(old >= Level::Recognized)
                                + usize::from(hit);
                            area.mastered = area.mastered - usize::from(old == Level::Mastered)
                                + usize::from(p.level() == Level::Mastered);
                            for (master, n) in [(false, area.recognized), (true, area.mastered)] {
                                out.goals
                                    .get_mut(&Area {
                                        historical,
                                        id,
                                        master,
                                    })
                                    .unwrap()
                                    .update(n, date);
                            }
                        }
                    }
                }
            }
            for (goal, state) in &mut out.goals {
                let value = match goal {
                    Towns(_) => counts[0],
                    Regions(_) => counts[1],
                    Pairs(_) => pairs.len(),
                    Streak(_) => best,
                    Completed => 1,
                    Perfect if score.correct == score.evaluated => 1,
                    Perfect | Area { .. } => continue,
                };
                state.update(value, date);
            }
        }
        out
    }
}
