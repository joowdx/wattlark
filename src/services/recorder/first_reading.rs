//! What a new meter told while it was added, shown until its poller has read it: the owner sees
//! each channel's power at once and knows which machine it measures (022 AS2-4).

use super::Recorder;
use crate::models::{Fitting, Meter, MeterChannel, Reading};
use crate::services::live_feed::{ChannelLive, PollState};
use crate::services::meter_driver::{ChannelRead, MeterRead};

impl Recorder {
    /// Shown only, not stored: the poller stores its own readings.
    pub async fn show_first(
        &self,
        meter: &Meter,
        read: &MeterRead,
        now_ms: i64,
    ) -> laravel::Result<()> {
        let fitted = Fitting::open_for_meter(meter.id).await?;
        for (channel, told) in MeterChannel::of(meter.id).await?.iter().zip(&read.channels) {
            let ChannelRead::Sample(sample) = told else {
                continue;
            };
            let on = fitted.iter().find(|f| f.channel_id == channel.id);
            let machine = on.map(|f| f.machine_id);
            let reading = Reading {
                channel_id: channel.id,
                ts_ms: now_ms,
                shop_id: meter.shop_id,
                machine_id: machine,
                power_w: sample.power_w.abs(),
                voltage_v: sample.voltage_v,
                current_a: sample.current_a,
                relay_on: sample.relay_on,
            };
            let init = || ChannelLive {
                meter: meter.id,
                shop: meter.shop_id,
                machine,
                state: PollState::Recording,
                gap_cause: None,
                since_ms: now_ms,
                ip: meter.last_ip.clone(),
                last_reading: None,
                tick_mono: i64::MIN,
                status: None,
            };
            self.live().update(channel.id, init, |live| {
                live.last_reading.get_or_insert(reading);
            });
        }
        Ok(())
    }
}
