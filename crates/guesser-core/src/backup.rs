use crate::{geography::MunicipalityId, play::Maps, progress::*};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Backup {
    pub exported_at: String,
    pub dataset: String,
    pub profile: Profile,
}

fn timestamp(s: &str) -> bool {
    let pattern = b"0000-00-00T00:00:00.000Z";
    if s.len() != pattern.len()
        || !s.bytes().zip(pattern).all(|(c, &p)| {
            if p == b'0' {
                c.is_ascii_digit()
            } else {
                c == p
            }
        })
    {
        return false;
    }
    let n = |i| s[i..i + 2].parse::<usize>().unwrap();
    let y = s[..4].parse::<usize>().unwrap();
    let leap = y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    let days = [
        0,
        31,
        28 + usize::from(leap),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    n(5) <= 12 && (1..=days[n(5)]).contains(&n(8)) && n(11) < 24 && n(14) < 60 && n(17) < 60
}
impl Backup {
    pub fn encode(&self) -> String {
        serde_json::to_string(self).unwrap()
    }
    pub fn parse(raw: &str, maps: Maps<'_>) -> Option<Self> {
        let version = maps.version();
        // M3 and M4 saved the bare schema 1 profile.
        let b = if let Ok(b) = serde_json::from_str::<Self>(raw) {
            if !timestamp(&b.exported_at) || b.dataset != version {
                return None;
            }
            b
        } else {
            Self {
                exported_at: String::new(),
                dataset: version.clone(),
                profile: serde_json::from_str(raw).ok()?,
            }
        };
        let p = &b.profile;
        if !p.valid() || !matches!(p.settings.language.as_deref(), None | Some("en" | "it")) {
            return None;
        }
        let edges = maps.atlas.adjacency.as_ref()?.index();
        let regions: BTreeSet<_> = maps.history.approved_regions().map(|r| r.id.0).collect();
        let mut pools = BTreeMap::new();
        for g in &p.games {
            let s = &g.key.scope;
            if g.id.len() != 16
                || !g
                    .id
                    .bytes()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
                || (!g.date.is_empty() && !timestamp(&g.date))
                || g.key.dataset != version
                || g.key.rules != 1
                || (s.mode != Mode::Borders && s.historical != Scope::new(s.mode).historical)
                || (s.mode == Mode::Subregions) != s.areas.is_empty()
                || (s.historical && !s.areas.is_subset(&regions))
            {
                return None;
            }
            let expected = pools.entry(s).or_insert_with(|| {
                let mut targets = BTreeSet::new();
                if s.mode == Mode::Subregions {
                    targets.extend(regions.iter().map(|&id| Target { id, origin: None }));
                } else if let Ok(pool) = maps.pool(s) {
                    for MunicipalityId(id) in pool {
                        if s.mode == Mode::Borders {
                            if let Some(ns) = edges.get(&MunicipalityId(id)) {
                                targets.extend(ns.iter().map(|n| Target {
                                    id: n.0,
                                    origin: Some(id),
                                }));
                            }
                        } else {
                            targets.insert(Target { id, origin: None });
                        }
                    }
                }
                targets
            });
            if (!g.review && expected.len() != g.answers.len())
                || g.answers.iter().any(|(t, _)| !expected.contains(t))
            {
                return None;
            }
        }
        Some(b)
    }
}
