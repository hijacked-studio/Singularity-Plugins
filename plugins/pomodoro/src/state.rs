pub(crate) const FOCUS_SEC: u32 = 25 * 60;
pub(crate) const SHORT_SEC: u32 = 5 * 60;
pub(crate) const LONG_SEC: u32 = 15 * 60;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Mode {
    Focus,
    Short,
    Long,
}

impl Mode {
    pub(crate) fn from_slug(s: &str) -> Self {
        match s {
            "short" => Self::Short,
            "long" => Self::Long,
            _ => Self::Focus,
        }
    }

    pub(crate) const fn slug(self) -> &'static str {
        match self {
            Self::Focus => "focus",
            Self::Short => "short",
            Self::Long => "long",
        }
    }

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Focus => "FOCUS",
            Self::Short => "SHORT BREAK",
            Self::Long => "LONG BREAK",
        }
    }

    pub(crate) const fn duration_sec(self) -> u32 {
        match self {
            Self::Focus => FOCUS_SEC,
            Self::Short => SHORT_SEC,
            Self::Long => LONG_SEC,
        }
    }

    pub(crate) const fn next(self) -> Self {
        match self {
            Self::Focus => Self::Short,
            Self::Short => Self::Long,
            Self::Long => Self::Focus,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct TimerState {
    pub(crate) mode: Mode,
    pub(crate) remaining_sec: u32,
    pub(crate) running: bool,
    pub(crate) sessions: u32,
}

impl Default for TimerState {
    fn default() -> Self {
        Self {
            mode: Mode::Focus,
            remaining_sec: FOCUS_SEC,
            running: false,
            sessions: 0,
        }
    }
}

impl TimerState {
    pub(crate) fn from_json(json: &str) -> Self {
        let mode = extract_str(json, "mode").map_or(Mode::Focus, Mode::from_slug);
        let remaining_sec =
            extract_u32(json, "remaining_sec").unwrap_or_else(|| mode.duration_sec());
        let running = extract_bool(json, "running").unwrap_or(false);
        let sessions = extract_u32(json, "sessions").unwrap_or(0);
        Self {
            mode,
            remaining_sec: remaining_sec.min(LONG_SEC.max(FOCUS_SEC)),
            running,
            sessions,
        }
    }

    pub(crate) fn to_json(self) -> String {
        format!(
            r#"{{"mode":"{}","remaining_sec":{},"running":{},"sessions":{}}}"#,
            self.mode.slug(),
            self.remaining_sec,
            self.running,
            self.sessions
        )
    }

    pub(crate) fn format_mm_ss(self) -> String {
        let m = self.remaining_sec / 60;
        let s = self.remaining_sec % 60;
        format!("{m:02}:{s:02}")
    }

    pub(crate) fn tick(&mut self) -> bool {
        if !self.running {
            return false;
        }
        if self.remaining_sec > 1 {
            self.remaining_sec -= 1;
            return false;
        }
        if self.mode == Mode::Focus {
            self.sessions = self.sessions.saturating_add(1);
        }
        self.running = false;
        self.remaining_sec = 0;
        true
    }
}

pub(crate) fn extract_str<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!(r#""{key}""#);
    let idx = json.find(&needle)? + needle.len();
    let rest = json
        .get(idx..)?
        .trim_start()
        .strip_prefix(':')?
        .trim_start();
    let body = rest.strip_prefix('"')?;
    let end = body.find('"')?;
    body.get(..end)
}

pub(crate) fn extract_u32(json: &str, key: &str) -> Option<u32> {
    let needle = format!(r#""{key}""#);
    let idx = json.find(&needle)? + needle.len();
    let rest = json
        .get(idx..)?
        .trim_start()
        .strip_prefix(':')?
        .trim_start();
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    digits.parse::<u32>().ok()
}

pub(crate) fn extract_bool(json: &str, key: &str) -> Option<bool> {
    let needle = format!(r#""{key}""#);
    let idx = json.find(&needle)? + needle.len();
    let rest = json
        .get(idx..)?
        .trim_start()
        .strip_prefix(':')?
        .trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}
