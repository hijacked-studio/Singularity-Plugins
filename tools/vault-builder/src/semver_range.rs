//! Semver parsing, comparison, and revocation range matching matching
//! Singularity's `plugin-api` vault validator.

use std::cmp::Ordering;

pub(crate) const MAX_SEMVER_RANGE_BYTES: usize = 128;
pub(crate) const MAX_SEMVER_RANGE_CLAUSES: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParsedSemver<'a> {
    pub(crate) major: u64,
    pub(crate) minor: u64,
    pub(crate) patch: u64,
    prerelease: Option<&'a str>,
}

impl<'a> ParsedSemver<'a> {
    pub(crate) fn parse(raw: &'a str) -> Option<Self> {
        if raw.is_empty() || raw.trim() != raw {
            return None;
        }
        let no_v = raw.strip_prefix('v').unwrap_or(raw);
        let before_build = match no_v.split_once('+') {
            Some((left, b)) => {
                if !is_valid_build_metadata(b) {
                    return None;
                }
                left
            }
            None => no_v,
        };
        let (core, prerelease) = match before_build.split_once('-') {
            Some((c, p)) if !p.is_empty() => (c, Some(p)),
            Some(_) => return None,
            None => (before_build, None),
        };
        let mut parts = core.split('.');
        let major = parse_numeric_part(parts.next()?)?;
        let minor = parse_numeric_part(parts.next()?)?;
        let patch = parse_numeric_part(parts.next()?)?;
        if parts.next().is_some() {
            return None;
        }
        if let Some(pre) = prerelease
            && !is_valid_prerelease(pre)
        {
            return None;
        }
        Some(Self {
            major,
            minor,
            patch,
            prerelease,
        })
    }

    pub(crate) fn canonical_key(&self) -> (u64, u64, u64, Option<&'a str>) {
        (self.major, self.minor, self.patch, self.prerelease)
    }

    pub(crate) fn cmp_semver(&self, other: &Self) -> Ordering {
        let core_ord =
            (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch));
        if core_ord != Ordering::Equal {
            return core_ord;
        }
        match (self.prerelease, other.prerelease) {
            (None, None) => Ordering::Equal,
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (Some(a), Some(b)) => cmp_prerelease(a, b),
        }
    }
}

fn parse_numeric_part(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if s.len() > 1 && s.starts_with('0') {
        return None;
    }
    s.parse::<u64>().ok()
}

fn is_valid_build_metadata(b: &str) -> bool {
    !b.is_empty()
        && b.split('.').all(|id| {
            !id.is_empty()
                && id
                    .bytes()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == b'-')
        })
}

fn is_valid_prerelease(pre: &str) -> bool {
    pre.split('.').all(|id| {
        if id.is_empty()
            || !id
                .bytes()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == b'-')
        {
            return false;
        }
        let all_digits = id.bytes().all(|ch| ch.is_ascii_digit());
        !(all_digits && id.len() > 1 && id.starts_with('0'))
    })
}

fn cmp_prerelease(a: &str, b: &str) -> Ordering {
    let mut ia = a.split('.');
    let mut ib = b.split('.');
    loop {
        match (ia.next(), ib.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(pa), Some(pb)) => {
                let na = pa.bytes().all(|c| c.is_ascii_digit());
                let nb = pb.bytes().all(|c| c.is_ascii_digit());
                let ord = match (na, nb) {
                    (true, true) => pa.len().cmp(&pb.len()).then_with(|| pa.cmp(pb)),
                    (true, false) => Ordering::Less,
                    (false, true) => Ordering::Greater,
                    (false, false) => pa.cmp(pb),
                };
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

pub(crate) fn is_valid_semver(raw: &str) -> bool {
    ParsedSemver::parse(raw).is_some()
}

pub(crate) fn compare_semver(a: &str, b: &str) -> Option<Ordering> {
    let pa = ParsedSemver::parse(a)?;
    let pb = ParsedSemver::parse(b)?;
    Some(pa.cmp_semver(&pb))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RangeOp {
    Eq,
    Lt,
    Le,
    Gt,
    Ge,
    Caret,
    Tilde,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RangeClause<'a> {
    op: RangeOp,
    target: &'a str,
}

fn parse_clause(raw: &str) -> Option<RangeClause<'_>> {
    let clause = raw.trim();
    if clause.is_empty() {
        return None;
    }
    let (op, rest) = if let Some(r) = clause.strip_prefix(">=") {
        (RangeOp::Ge, r)
    } else if let Some(r) = clause.strip_prefix("<=") {
        (RangeOp::Le, r)
    } else if let Some(r) = clause.strip_prefix('>') {
        (RangeOp::Gt, r)
    } else if let Some(r) = clause.strip_prefix('<') {
        (RangeOp::Lt, r)
    } else if let Some(r) = clause.strip_prefix('=') {
        (RangeOp::Eq, r)
    } else if let Some(r) = clause.strip_prefix('^') {
        (RangeOp::Caret, r)
    } else if let Some(r) = clause.strip_prefix('~') {
        (RangeOp::Tilde, r)
    } else {
        (RangeOp::Eq, clause)
    };
    let target = rest.trim();
    let parsed = ParsedSemver::parse(target)?;
    if matches!(op, RangeOp::Caret | RangeOp::Tilde) && upper_bound(op, &parsed).is_none() {
        return None;
    }
    Some(RangeClause { op, target })
}

fn upper_bound(op: RangeOp, base: &ParsedSemver<'_>) -> Option<(u64, u64, u64)> {
    match op {
        RangeOp::Caret => {
            if base.major > 0 {
                Some((base.major.checked_add(1)?, 0, 0))
            } else if base.minor > 0 {
                Some((0, base.minor.checked_add(1)?, 0))
            } else {
                Some((0, 0, base.patch.checked_add(1)?))
            }
        }
        RangeOp::Tilde => Some((base.major, base.minor.checked_add(1)?, 0)),
        _ => None,
    }
}

#[cfg(test)]
fn clause_matches(clause: RangeClause<'_>, candidate: &ParsedSemver<'_>) -> bool {
    let Some(target) = ParsedSemver::parse(clause.target) else {
        return false;
    };
    let ord = candidate.cmp_semver(&target);
    match clause.op {
        RangeOp::Eq => ord == Ordering::Equal,
        RangeOp::Lt => ord == Ordering::Less,
        RangeOp::Le => ord != Ordering::Greater,
        RangeOp::Gt => ord == Ordering::Greater,
        RangeOp::Ge => ord != Ordering::Less,
        RangeOp::Caret | RangeOp::Tilde => {
            if ord == Ordering::Less {
                return false;
            }
            let Some((maj, min, pat)) = upper_bound(clause.op, &target) else {
                return false;
            };
            (candidate.major, candidate.minor, candidate.patch) < (maj, min, pat)
        }
    }
}

pub(crate) fn is_valid_semver_range(spec: &str) -> bool {
    if spec.is_empty() || spec.len() > MAX_SEMVER_RANGE_BYTES || spec.trim() != spec {
        return false;
    }
    if spec == "*" {
        return true;
    }
    let mut count = 0usize;
    for part in spec.split(',') {
        count += 1;
        if count > MAX_SEMVER_RANGE_CLAUSES || parse_clause(part).is_none() {
            return false;
        }
    }
    count > 0
}

#[cfg(test)]
pub(crate) fn matches_semver_range(spec: &str, version: &str) -> bool {
    if spec.is_empty() || spec.len() > MAX_SEMVER_RANGE_BYTES || spec.trim() != spec {
        return false;
    }
    if spec == "*" {
        return true;
    }
    let Some(candidate) = ParsedSemver::parse(version) else {
        let trimmed = version.trim();
        let target = spec.strip_prefix('=').map_or(spec, str::trim);
        return !trimmed.is_empty() && target == trimmed;
    };
    let mut count = 0usize;
    for part in spec.split(',') {
        count += 1;
        if count > MAX_SEMVER_RANGE_CLAUSES {
            return false;
        }
        let Some(clause) = parse_clause(part) else {
            return false;
        };
        if !clause_matches(clause, &candidate) {
            return false;
        }
    }
    count > 0
}
