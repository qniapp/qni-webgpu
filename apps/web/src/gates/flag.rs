use super::GateKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct FlagName(String);

impl FlagName {
    pub(crate) fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty()
            || trimmed
                .chars()
                .any(|c| c.is_whitespace() || matches!(c, '&' | '!' | '¬' | '<' | '>'))
        {
            return None;
        }
        Some(Self(trimmed.to_owned()))
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct FlagLiteral {
    pub(crate) name: FlagName,
    pub(crate) negated: bool,
}

impl FlagLiteral {
    pub(crate) fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        let (negated, rest) = if let Some(r) = trimmed.strip_prefix('!') {
            (true, r)
        } else if let Some(r) = trimmed.strip_prefix('¬') {
            (true, r)
        } else {
            (false, trimmed)
        };
        let name = FlagName::parse(rest)?;
        Some(Self { name, negated })
    }

    pub(crate) fn expected_bit(&self) -> bool {
        !self.negated
    }

    pub(crate) fn display_text(&self) -> String {
        if self.negated {
            format!("!{}", self.name.as_str())
        } else {
            self.name.as_str().to_owned()
        }
    }
}

/// Non-empty conjunction of classical flag literals (e.g. `s0`, `!a`, `s0&!s1`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct FlagCondition(Vec<FlagLiteral>);

impl FlagCondition {
    #[cfg(test)]
    pub(crate) fn from_single(name: FlagName) -> Self {
        Self(vec![FlagLiteral {
            name,
            negated: false,
        }])
    }

    pub(crate) fn from_literals(literals: Vec<FlagLiteral>) -> Option<Self> {
        let mut deduped: Vec<FlagLiteral> = Vec::with_capacity(literals.len());
        for lit in literals {
            if !deduped.contains(&lit) {
                deduped.push(lit);
            }
        }
        (!deduped.is_empty()).then_some(Self(deduped))
    }

    pub(crate) fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        let mut literals = Vec::new();
        for part in trimmed.split('&') {
            literals.push(FlagLiteral::parse(part)?);
        }
        Self::from_literals(literals)
    }

    pub(crate) fn literals(&self) -> &[FlagLiteral] {
        &self.0
    }

    pub(crate) fn single_positive(&self) -> Option<&FlagName> {
        match self.0.as_slice() {
            [FlagLiteral {
                name,
                negated: false,
            }] => Some(name),
            _ => None,
        }
    }

    /// True if the conjunction contains both `x` and `!x`.
    pub(crate) fn has_contradiction(&self) -> bool {
        self.0.iter().any(|a| {
            self.0
                .iter()
                .any(|b| a.name == b.name && a.negated != b.negated)
        })
    }

    pub(crate) fn display_text(&self) -> String {
        self.0
            .iter()
            .map(FlagLiteral::display_text)
            .collect::<Vec<_>>()
            .join("&")
    }

    /// 3-state UI chip toggle for `name`: absent → positive (`s0`) → negated (`!s0`) → absent.
    pub(crate) fn toggle_flag(current: Option<&Self>, name: &FlagName) -> Option<Self> {
        let mut literals = current.map(|c| c.0.clone()).unwrap_or_default();
        if let Some(pos) = literals.iter().position(|lit| lit.name == *name) {
            if !literals[pos].negated {
                literals[pos].negated = true;
            } else {
                literals.remove(pos);
            }
        } else {
            literals.push(FlagLiteral {
                name: name.clone(),
                negated: false,
            });
        }
        Self::from_literals(literals)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum GateFlag {
    Set(FlagName),
    If(FlagCondition),
}

impl GateFlag {
    pub(crate) fn fits(&self, kind: GateKind) -> bool {
        match self {
            Self::Set(_) => kind == GateKind::Measurement,
            Self::If(_) => kind.is_ifable(),
        }
    }

    pub(crate) fn label_prefix(&self) -> Option<&'static str> {
        match self {
            Self::Set(_) => None,
            Self::If(_) => Some("if"),
        }
    }

    pub(crate) fn label_text(&self) -> String {
        match self {
            Self::Set(name) => name.as_str().to_owned(),
            Self::If(cond) => cond.display_text(),
        }
    }

    pub(crate) fn token_suffix(&self) -> String {
        match self {
            Self::Set(name) => format!(">{}", name.as_str()),
            Self::If(cond) => format!("<{}", cond.display_text()),
        }
    }

    pub(crate) fn split_token(token: &str) -> Option<(&str, Option<Self>)> {
        if let Some(raw_name) = token.strip_prefix("Measure>") {
            if raw_name.trim().is_empty() {
                return Some(("Measure", None));
            }
            return FlagName::parse(raw_name).map(|name| ("Measure", Some(Self::Set(name))));
        }
        let Some((base, raw_cond)) = token.split_once('<') else {
            return Some((token, None));
        };
        if !GateKind::from_url_token(base).is_some_and(GateKind::is_ifable) {
            return None;
        }
        if raw_cond.trim().is_empty() {
            return Some((base, None));
        }
        FlagCondition::parse(raw_cond).map(|cond| (base, Some(Self::If(cond))))
    }
}

impl GateKind {
    /// qni の回路 JSON で `<cond` の条件を書けるゲート。qni の要素では
    /// P / Rx / Ry / Rz も `if` 属性を持つが、JSON の読み書き
    /// (`angleParameter` / `tA`) が角度しか扱わないため条件を保存できない。
    pub(crate) fn is_ifable(self) -> bool {
        matches!(
            self,
            GateKind::H
                | GateKind::X
                | GateKind::Y
                | GateKind::Z
                | GateKind::SqrtX
                | GateKind::S
                | GateKind::SDagger
                | GateKind::T
                | GateKind::TDagger
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(raw: &str) -> FlagName {
        FlagName::parse(raw).expect("test flag name must be non-empty")
    }

    fn cond(raw: &str) -> FlagCondition {
        FlagCondition::parse(raw).expect("test condition must parse")
    }

    #[test]
    fn measure_token_sets_named_flag() {
        assert_eq!(
            GateFlag::split_token("Measure>aliceX"),
            Some(("Measure", Some(GateFlag::Set(name("aliceX")))))
        );
    }

    #[test]
    fn conditional_token_reads_named_flag() {
        assert_eq!(
            GateFlag::split_token("X<aliceX"),
            Some((
                "X",
                Some(GateFlag::If(FlagCondition::from_single(name("aliceX"))))
            ))
        );
    }

    #[test]
    fn multi_literal_and_negated_conditions_parse_and_round_trip() {
        assert_eq!(
            GateFlag::split_token("X<s0&!s1"),
            Some(("X", Some(GateFlag::If(cond("s0&!s1")))))
        );
        assert_eq!(GateFlag::If(cond("s0 & !s1")).token_suffix(), "<s0&!s1");
        assert_eq!(GateFlag::If(cond("¬s0 & s1")).token_suffix(), "<!s0&s1");
        assert!(cond("s0&!s0").has_contradiction());
        assert!(!cond("s0&!s1").has_contradiction());
    }

    #[test]
    fn malformed_conditions_are_rejected() {
        assert_eq!(GateFlag::split_token("X<s0&&s1"), None);
        assert_eq!(GateFlag::split_token("X<!"), None);
        assert_eq!(GateFlag::split_token("X<s0&"), None);
        assert_eq!(GateFlag::split_token("Measure>s0&s1"), None);
    }

    #[test]
    fn toggle_flag_cycles_absent_positive_negated_absent() {
        let s0 = name("s0");
        let s1 = name("s1");
        let c1 = FlagCondition::toggle_flag(None, &s0).unwrap();
        assert_eq!(c1.display_text(), "s0");
        let c2 = FlagCondition::toggle_flag(Some(&c1), &s1).unwrap();
        assert_eq!(c2.display_text(), "s0&s1");
        let c3 = FlagCondition::toggle_flag(Some(&c2), &s1).unwrap();
        assert_eq!(c3.display_text(), "s0&!s1");
        let c4 = FlagCondition::toggle_flag(Some(&c3), &s1).unwrap();
        assert_eq!(c4.display_text(), "s0");
        let c5 = FlagCondition::toggle_flag(Some(&c4), &s0).unwrap();
        assert_eq!(c5.display_text(), "!s0");
        assert_eq!(FlagCondition::toggle_flag(Some(&c5), &s0), None);
    }

    #[test]
    fn dagger_conditional_token_keeps_the_dagger_base() {
        assert_eq!(
            GateFlag::split_token("T†<f"),
            Some(("T†", Some(GateFlag::If(cond("f")))))
        );
    }

    #[test]
    fn flag_name_is_trimmed() {
        assert_eq!(
            GateFlag::split_token("H< bobH "),
            Some(("H", Some(GateFlag::If(cond("bobH")))))
        );
    }

    #[test]
    fn blank_flag_name_drops_the_flag() {
        assert_eq!(GateFlag::split_token("Measure> "), Some(("Measure", None)));
    }

    #[test]
    fn plain_gate_has_no_flag() {
        assert_eq!(GateFlag::split_token("H"), Some(("H", None)));
    }

    #[test]
    fn measure_rejects_if_syntax() {
        assert_eq!(GateFlag::split_token("Measure<a"), None);
    }

    #[test]
    fn parametric_gate_rejects_if_syntax() {
        assert_eq!(GateFlag::split_token("Rx(π_2)<a"), None);
    }

    #[test]
    fn if_flag_displays_if_prefix_and_set_flag_does_not() {
        assert_eq!(GateFlag::If(cond("aliceX")).label_prefix(), Some("if"));
        assert_eq!(GateFlag::Set(name("aliceX")).label_prefix(), None);
    }

    #[test]
    fn flag_fits_only_its_gate_kinds() {
        assert!(!GateFlag::Set(name("a")).fits(GateKind::X));
        assert!(!GateFlag::If(cond("a")).fits(GateKind::Swap));
    }
}
