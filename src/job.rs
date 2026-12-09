// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: Copyright (c) 2026 John Ray <996351336@qq.com>

//! App-layer job helpers (zapi keeps only thin add_job/wake primitives).

use std::sync::mpsc;

use zuqe_zapi::{ZqCtx, ZqGcTrace, ZqGcTraceCtx, ZqJob, ZqPoll, ZqWakeSender};

/// Spawn a no-hold, drain-all event job. The returned sender wakes the JS loop on send/drop.
pub(crate) fn spawn_event_job<T, F>(
    cx: ZqCtx<'_>,
    label: &'static str,
    handler: F,
) -> ZqWakeSender<T>
where
    T: 'static,
    F: FnMut(ZqCtx<'_>, T) + 'static,
{
    struct EventJob<T, F> {
        label: &'static str,
        rx: mpsc::Receiver<T>,
        handler: F,
    }
    impl<T, F> ZqGcTrace for EventJob<T, F> {
        fn trace(&self, _: &mut ZqGcTraceCtx) {}
    }
    impl<T, F> ZqJob for EventJob<T, F>
    where
        T: 'static,
        F: FnMut(ZqCtx<'_>, T) + 'static,
    {
        fn run(&mut self, cx: ZqCtx<'_>) -> ZqPoll {
            loop {
                match self.rx.try_recv() {
                    Ok(msg) => {
                        (self.handler)(cx, msg);
                        #[cfg(debug_assertions)]
                        if !cx.take_exception().is_undefined() {
                            eprintln!("[event job:{}] handler left exception", self.label);
                        }
                    }
                    Err(mpsc::TryRecvError::Empty) => return ZqPoll::AgainNoHold,
                    Err(mpsc::TryRecvError::Disconnected) => return ZqPoll::Done,
                }
            }
        }
    }

    let (sender, rx) = cx.wake_channel::<T>();
    cx.add_job(EventJob { label, rx, handler }, &[]);
    sender
}
