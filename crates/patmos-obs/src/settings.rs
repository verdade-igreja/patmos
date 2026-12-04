//! The four `settings` rows the operator window stores for obs-websocket.

/// obs-websocket's own default port.
pub const DEFAULT_PORT: u16 = 4455;

/// What the panel last saved. The password is the text the operator typed.
#[derive(Clone, PartialEq, Eq)]
pub struct ObsSettings {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    pub password: String,
}

impl std::fmt::Debug for ObsSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ObsSettings")
            .field("enabled", &self.enabled)
            .field("host", &self.host)
            .field("port", &self.port)
            .field("password", &"<redacted>")
            .finish()
    }
}

impl ObsSettings {
    /// Absent keys are off, an empty host, port [`DEFAULT_PORT`], and an empty password.
    ///
    /// The host is trimmed. The password is kept as stored, spaces included: it is compared
    /// with what OBS has, and trimming would make a deliberate space fail for no visible reason.
    /// A port of `0` or any text that is not a `u16` uses the default.
    pub fn parse(
        enabled: Option<&str>,
        host: Option<&str>,
        port: Option<&str>,
        password: Option<&str>,
    ) -> Self {
        Self {
            enabled: enabled.is_some_and(|value| value.trim() == "1"),
            host: host.unwrap_or("").trim().to_owned(),
            port: parse_port(port),
            password: password.unwrap_or("").to_owned(),
        }
    }
}

fn parse_port(value: Option<&str>) -> u16 {
    value
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .and_then(|text| text.parse::<u16>().ok())
        .filter(|port| *port > 0)
        .unwrap_or(DEFAULT_PORT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_rows_are_off_on_the_default_port() {
        let settings = ObsSettings::parse(None, None, None, None);
        assert!(!settings.enabled);
        assert_eq!(settings.host, "");
        assert_eq!(settings.port, DEFAULT_PORT);
        assert_eq!(settings.password, "");
    }

    #[test]
    fn a_saved_row_is_read_back() {
        let settings = ObsSettings::parse(
            Some("1"),
            Some(" 192.168.0.20 "),
            Some("4455"),
            Some("segredo"),
        );
        assert!(settings.enabled);
        assert_eq!(settings.host, "192.168.0.20");
        assert_eq!(settings.port, 4455);
        assert_eq!(settings.password, "segredo");
    }

    #[test]
    fn the_password_keeps_spaces_and_a_bad_port_falls_back() {
        let settings = ObsSettings::parse(Some("0"), Some("   "), Some("nope"), Some(" x "));
        assert!(!settings.enabled);
        assert_eq!(settings.host, "");
        assert_eq!(settings.port, DEFAULT_PORT);
        assert_eq!(settings.password, " x ");

        let zero = ObsSettings::parse(Some("1"), None, Some("0"), Some(""));
        assert!(zero.enabled);
        assert_eq!(zero.port, DEFAULT_PORT);
        assert_eq!(zero.password, "");

        let wide = ObsSettings::parse(None, None, Some("99999"), None);
        assert_eq!(wide.port, DEFAULT_PORT);
    }
}
