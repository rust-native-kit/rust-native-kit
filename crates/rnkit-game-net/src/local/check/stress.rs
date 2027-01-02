//! A fixed tick drives simulated effects. Wait only for data that has
//! already been submitted to the OS, never for a simulated round trip.
use super::*;

pub(super) fn verify(
    stats: NetworkStats,
    server: &ServerMetrics,
    traffic: Traffic,
) -> LocalResult<()> {
    for q in [stats.inputs, stats.snapshots] {
        if q.overflow != 0
            || q.pending != 0
            || q.retired != 0
            || q.offered + q.duplicates != q.lost + q.released
        {
            return Err(LocalError::Check(
                "draining simulated queues. Reduce the number or size of bursts",
            ));
        }
    }
    let s = server.inputs;
    if s.rejected_sequence != 0 {
        return Err(LocalError::Check(
            "accepting inputs after loss. Check Limits::max_sequence_gap for this tick rate",
        ));
    }
    // One new, unsimulated input per client at the end of each phase. A
    // packet either adds its newest input, plus any it recovered, or is stale.
    if server.online != 0
        || server.expired != 0
        || server.joined != 3
        || s.pending != 0
        || s.rejected != s.rejected_stale
        || s.accepted != s.consumed + s.coalesced_idle + s.dropped_late
        || s.accepted - s.recovered + s.rejected != stats.inputs.released + 4
        || traffic.rejected != s.rejected_stale
        || traffic.dropped != 0
    {
        return Err(LocalError::Check(
            "accounting for submitted, consumed and stale inputs after recovery",
        ));
    }
    Ok(())
}

fn inbound<S, I: ClientInput>(clients: &[LocalClient<S, I>; 2]) -> u64 {
    clients.iter().map(|c| c.traffic().received).sum()
}

impl<G: Game, I: ClientInput + Serialize + DeserializeOwned> LocalServer<G, I> {
    fn send_pair<S: Serialize>(
        &mut self,
        clients: &mut [LocalClient<S, I>; 2],
        input: &mut impl FnMut(usize, u64) -> I,
        view: &mut impl FnMut(&GameServer<G, I>, Peer) -> S,
    ) -> LocalResult<()> {
        let tick = self.server().ticks();
        let target = self.traffic().received + 2;
        for (i, c) in clients.iter_mut().enumerate() {
            c.send(input(i, tick))?;
            if c.traffic().dropped > 0 {
                return Err(LocalError::Check(
                    "sending both inputs over loopback. The socket is busy",
                ));
            }
        }
        until("reading both inputs from loopback", || {
            self.advance(Duration::ZERO, &mut *view)?;
            Ok(self.traffic().received >= target)
        })
    }

    fn observe<S: Serialize + DeserializeOwned>(
        &mut self,
        clients: &mut [LocalClient<S, I>; 2],
        view: &mut impl FnMut(&GameServer<G, I>, Peer) -> S,
        phase: &mut NetworkPhase,
    ) -> LocalResult<()> {
        let sent = self.traffic().snapshots;
        let frame = self.step(&mut *view)?;
        if frame.expired > 0 {
            return Err(LocalError::Check(
                "keeping both streams open. Increase ServerConfig::idle_ticks to cover the interruption",
            ));
        }
        let target = inbound(clients) + (self.traffic().snapshots - sent);
        until("draining the two client sockets", || {
            for c in &mut *clients {
                c.poll()?;
            }
            Ok(inbound(clients) >= target && clients.iter().all(|c| !c.catching_up()))
        })?;
        for c in clients {
            let latest = c
                .server_tick()
                .ok_or(LocalError::Check("measuring the last received view"))?;
            phase.peak_snapshot_age_ticks = phase
                .peak_snapshot_age_ticks
                .max(frame.tick.saturating_sub(latest));
            phase.peak_unconfirmed = phase
                .peak_unconfirmed
                .max(c.sent_sequence() - c.acknowledged());
        }
        Ok(())
    }

    pub(super) fn run_network_phase<S: Serialize + DeserializeOwned>(
        &mut self,
        clients: &mut [LocalClient<S, I>; 2],
        input: &mut impl FnMut(usize, u64) -> I,
        view: &mut impl FnMut(&GameServer<G, I>, Peer) -> S,
        phase: &mut NetworkPhase,
    ) -> LocalResult<[Snapshot<S>; 2]> {
        phase.start_tick = self.server().ticks();
        let hz = u64::from(self.protocol().rate.hz());
        phase.impaired_ticks = hz;
        self.network
            .as_mut()
            .ok_or(LocalError::Config)?
            .resume(phase.start_tick);
        let rejected =
            |c: &[LocalClient<S, I>; 2]| c.iter().map(|p| p.traffic().rejected).sum::<u64>();
        let initial = rejected(clients);
        for _ in 0..hz {
            self.send_pair(clients, input, view)?;
            self.observe(clients, view, phase)?;
        }
        // Switch back to ordinary loopback without clearing a single queued packet.
        let recovery = self.server().ticks();
        self.network.as_mut().ok_or(LocalError::Config)?.recovering = true;
        loop {
            let stats = self.network_stats().ok_or(LocalError::Config)?;
            if stats.inputs.pending == 0
                && stats.snapshots.pending == 0
                && self.server().inputs().stats().pending == 0
            {
                break;
            }
            if self.server().ticks() - recovery > hz + 2 {
                return Err(LocalError::Check(
                    "recovering within one second. Check the input backlog",
                ));
            }
            self.observe(clients, view, phase)?;
        }
        phase.stale_snapshots = rejected(clients) - initial;
        self.send_pair(clients, input, view)?;
        for _ in 0..hz {
            let frame = self.step(&mut *view)?;
            if frame.expired != 0 {
                return Err(LocalError::Check(
                    "waiting for the first healthy publication. Check idle_ticks",
                ));
            }
            if frame.publish {
                let [a, b] = clients;
                let pair = [receive(a, frame.tick)?, receive(b, frame.tick)?];
                if pair[0].acknowledged != a.sent_sequence()
                    || pair[1].acknowledged != b.sent_sequence()
                {
                    return Err(LocalError::Check(
                        "confirming a fresh input after recovery. Check the sequence gap and queue limits",
                    ));
                }
                phase.recovery_ticks = frame.tick - recovery;
                return Ok(pair);
            }
        }
        Err(LocalError::Check(
            "publishing both recovered views. Check snapshot_hz",
        ))
    }
}
