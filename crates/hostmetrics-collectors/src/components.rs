//! Hardware component collector built on `sysinfo`.

use std::time::Duration;

use hostmetrics_model::{Capability, ComponentSnapshot};
use hostmetrics_plugin_api::{
    CollectContext, CollectError, Collector, CollectorId, CollectorMetadata, SnapshotBuilder,
};
use sysinfo::Components;

/// Stable identifier of the component collector.
pub const COLLECTOR_ID: &str = "components";

/// Samples temperature sensors and their thresholds.
pub struct ComponentCollector {
    components: Components,
}

impl ComponentCollector {
    /// Creates the collector and loads the sensor list.
    pub fn new() -> Result<Self, CollectError> {
        let components = Components::new_with_refreshed_list().map_err(|error| {
            CollectError::unavailable(format!("component information: {error}"))
        })?;
        Ok(Self { components })
    }
}

impl Collector for ComponentCollector {
    fn metadata(&self) -> CollectorMetadata {
        CollectorMetadata::new(
            CollectorId::new(COLLECTOR_ID),
            env!("CARGO_PKG_VERSION"),
            Duration::from_secs(5),
            &[Capability::Component],
        )
    }

    fn collect(
        &mut self,
        _ctx: &CollectContext<'_>,
        out: &mut SnapshotBuilder,
    ) -> Result<(), CollectError> {
        self.components.refresh(true);

        let mut components: Vec<ComponentSnapshot> = self
            .components
            .iter()
            .map(|component| ComponentSnapshot {
                id: component.id().map(str::to_owned),
                label: component.label().to_owned(),
                temperature_celsius: component.temperature(),
                max_celsius: component.max(),
                critical_celsius: component.critical(),
            })
            .collect();
        components.sort_by(|left, right| left.label.cmp(&right.label));
        out.set_components(components);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use time::OffsetDateTime;

    use super::*;

    #[test]
    fn collects_sorted_components() {
        let host = crate::host::detect_host_info();
        let mut builder = SnapshotBuilder::new(1, OffsetDateTime::now_utc(), host.clone());
        let mut collector = ComponentCollector::new().unwrap();

        collector
            .collect(
                &CollectContext {
                    now: OffsetDateTime::now_utc(),
                    host: &host,
                },
                &mut builder,
            )
            .unwrap();

        let snapshot = builder.build();
        assert!(
            snapshot
                .components
                .windows(2)
                .all(|pair| pair[0].label <= pair[1].label)
        );
        assert!(snapshot.validate().is_ok());
    }
}
