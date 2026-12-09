//! The collector trait.

use hostmetrics_model::HostInfo;
use time::OffsetDateTime;

use crate::{CollectError, CollectorMetadata, SnapshotBuilder};

/// Context available to every collector invocation.
#[derive(Debug, Clone, Copy)]
pub struct CollectContext<'a> {
    /// Current time in UTC.
    pub now: OffsetDateTime,
    /// Host identity captured at startup.
    pub host: &'a HostInfo,
}

/// A source of host metrics.
///
/// Collectors are stateful because they usually keep previous counters to
/// compute rates. They run on the sampler thread, so they do not need to be
/// `Sync`; they are `Send` so the sampler can own them in a dedicated thread.
pub trait Collector: Send {
    /// Returns the collector metadata.
    fn metadata(&self) -> CollectorMetadata;

    /// Collects metrics and writes them into `out`.
    fn collect(
        &mut self,
        ctx: &CollectContext<'_>,
        out: &mut SnapshotBuilder,
    ) -> Result<(), CollectError>;
}
