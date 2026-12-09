//! Configurable privacy policy applied by collectors.
//!
//! Command lines and user names are hidden by default because they are the
//! most sensitive fields in a snapshot. IP addresses stay visible because
//! they are required for network diagnostics; MAC addresses are hidden by
//! default because they are stable device identifiers. Operators can flip any
//! switch from the `[privacy]` section of the configuration.

/// Which identifying fields collectors expose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Privacy {
    /// Hide process command lines.
    pub redact_cmdline: bool,
    /// Hide process owner names.
    pub redact_users: bool,
    /// Hide network interface IP addresses.
    pub redact_ips: bool,
    /// Hide network interface MAC addresses.
    pub redact_macs: bool,
}

impl Default for Privacy {
    fn default() -> Self {
        Self {
            redact_cmdline: true,
            redact_users: true,
            redact_ips: false,
            redact_macs: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_hide_personal_and_device_identifiers() {
        let privacy = Privacy::default();
        assert!(privacy.redact_cmdline);
        assert!(privacy.redact_users);
        assert!(!privacy.redact_ips);
        assert!(privacy.redact_macs);
    }
}
