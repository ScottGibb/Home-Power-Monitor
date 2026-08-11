pub struct AsyncDelay;
impl embedded_hal_async::delay::DelayNs for AsyncDelay {
    async fn delay_ns(&mut self, ns: u32) {
        tokio::time::sleep(tokio::time::Duration::from_nanos(u64::from(ns))).await;
    }
}

pub struct SyncDelay;
impl embedded_hal::delay::DelayNs for SyncDelay {
    fn delay_ns(&mut self, ns: u32) {
        std::thread::sleep(std::time::Duration::from_nanos(u64::from(ns)));
    }
}
