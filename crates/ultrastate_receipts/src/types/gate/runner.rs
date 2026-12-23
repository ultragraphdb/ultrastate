// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Running jobs in parallel.

use std::collections::{BTreeMap, VecDeque};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

use super::group::{Event, Group};
use super::sample::Sample;
use crate::{Caps, Job, JobEnd, JobReport, ReceiptError};

/// The time between two samples while a job runs.
const INTERVAL: Duration = Duration::from_millis(200);
/// The time between two samples when only groups that ended are left to collect.
const SETTLING: Duration = Duration::from_millis(10);

/// Runs jobs, a number of them at a time, each under the same caps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Runner {
    jobs: usize,
    caps: Caps,
}

/// A job that runs or whose output is still read.
struct Running<T> {
    tag: T,
    group: Group,
    started: Instant,
    peak_kb: u64,
    capped: Option<JobEnd>,
    ended: Option<Option<i32>>,
    closed: bool,
}

/// The state of one call of [`Runner::run`].
struct Run<T> {
    waiting: VecDeque<(T, Job)>,
    running: BTreeMap<u64, Running<T>>,
    /// Groups whose job is reported, until a sample shows that none of their processes runs.
    ending: Vec<Group>,
    next: u64,
    sender: Sender<Event>,
    events: Receiver<Event>,
}

impl Runner {
    /// The runner of at most `jobs` jobs at a time, and at least one, each under `caps`.
    #[must_use]
    pub const fn new(jobs: usize, caps: Caps) -> Self {
        Self {
            jobs: if jobs == 0 { 1 } else { jobs },
            caps,
        }
    }

    /// Runs `jobs`, each with a tag of the caller's, and calls `done` on this thread with the tag
    /// and the report of each one as it ends. The jobs that `done` returns run before those that
    /// still wait; no cap is enforced while `done` runs. Returns when every job ended and no process of their groups is left. An error
    /// of `done`, of a job that cannot be started or of `ps` ends every job first.
    pub fn run<T>(
        &self,
        jobs: Vec<(T, Job)>,
        mut done: impl FnMut(T, JobReport) -> Result<Vec<(T, Job)>, ReceiptError>,
    ) -> Result<(), ReceiptError> {
        let (sender, events) = channel();
        let mut run = Run {
            waiting: jobs.into(),
            running: BTreeMap::new(),
            ending: Vec::new(),
            next: 0,
            sender,
            events,
        };
        let result = self.run_all(&mut run, &mut done);
        run.waiting.clear();
        for (_, each) in std::mem::take(&mut run.running) {
            run.ending.push(each.group);
        }
        let settled = run.settle();
        result.and(settled)
    }

    /// Runs the jobs of `run` until none waits or runs.
    fn run_all<T>(
        &self,
        run: &mut Run<T>,
        done: &mut impl FnMut(T, JobReport) -> Result<Vec<(T, Job)>, ReceiptError>,
    ) -> Result<(), ReceiptError> {
        let mut sample_at = Instant::now() + INTERVAL;
        loop {
            run.start(self.jobs)?;
            if run.running.is_empty() {
                return Ok(());
            }
            run.hear(sample_at);
            if Instant::now() >= sample_at {
                run.measure(self.caps)?;
                sample_at = Instant::now() + INTERVAL;
            }
            for (tag, report) in run.finished() {
                for job in done(tag, report)?.into_iter().rev() {
                    run.waiting.push_front(job);
                }
            }
        }
    }
}

impl<T> Run<T> {
    /// Starts waiting jobs until `jobs` run.
    fn start(&mut self, jobs: usize) -> Result<(), ReceiptError> {
        while self.running.len() < jobs {
            let Some((tag, job)) = self.waiting.pop_front() else {
                return Ok(());
            };
            let started = Instant::now();
            let group = Group::start(&job, self.next, &self.sender)?;
            let running = Running {
                tag,
                group,
                started,
                peak_kb: 0,
                capped: None,
                ended: None,
                closed: false,
            };
            let _new = self.running.insert(self.next, running);
            self.next += 1;
        }
        Ok(())
    }

    /// Waits for the next event, no longer than until `until`, and takes in all that are there.
    fn hear(&mut self, until: Instant) {
        let wait = until.saturating_duration_since(Instant::now());
        let mut event = self.events.recv_timeout(wait).ok();
        while let Some(heard) = event {
            match heard {
                Event::Ended(number, status) => {
                    if let Some(job) = self.running.get_mut(&number) {
                        job.ended = Some(status);
                    }
                }
                Event::Closed(number) => {
                    if let Some(job) = self.running.get_mut(&number) {
                        job.closed = true;
                    }
                }
            }
            event = self.events.try_recv().ok();
        }
    }

    /// Takes a sample: ends each group above one of the `caps`, ends again what is left of a
    /// group that was ended, and collects the groups of which nothing is left.
    fn measure(&mut self, caps: Caps) -> Result<(), ReceiptError> {
        let sample = Sample::take()?;
        for job in self.running.values_mut() {
            let size = sample.size(job.group.id());
            if job.ended.is_some() || job.capped.is_some() {
                // A process outside the group may hold the output open; it is not waited for.
                job.closed |= size.is_none();
                if size.is_some() {
                    job.group.end_again()?;
                }
                continue;
            }
            let held = u64::try_from(job.group.held() / 1024).unwrap_or(u64::MAX);
            let used = size.unwrap_or_default().saturating_add(held);
            job.peak_kb = job.peak_kb.max(used);
            if used > caps.memory_mb().saturating_mul(1024) {
                job.capped = Some(JobEnd::MemoryCap);
            } else if job.started.elapsed() > caps.time() {
                job.capped = Some(JobEnd::TimeCap);
            }
            if job.capped.is_some() {
                job.group.end();
            }
        }
        self.sweep(&sample)
    }

    /// Collects each ending group of which `sample` shows no process, and ends the others again.
    fn sweep(&mut self, sample: &Sample) -> Result<(), ReceiptError> {
        for mut group in std::mem::take(&mut self.ending) {
            if sample.size(group.id()).is_none() {
                group.collect()?;
            } else {
                group.end_again()?;
                self.ending.push(group);
            }
        }
        Ok(())
    }

    /// Takes out the jobs whose shell ended and whose output is read, each with its report.
    fn finished(&mut self) -> Vec<(T, JobReport)> {
        let over: Vec<u64> = self
            .running
            .iter()
            .filter(|(_, job)| job.ended.is_some() && job.closed)
            .map(|(number, _)| *number)
            .collect();
        let mut reports = Vec::new();
        for number in over {
            let Some(job) = self.running.remove(&number) else {
                continue;
            };
            let end = job
                .capped
                .unwrap_or(JobEnd::Finished(job.ended.unwrap_or_default()));
            let (output, time) = (job.group.take_output(), job.started.elapsed());
            let report = JobReport::new(end, output, time, job.peak_kb / 1024);
            self.ending.push(job.group);
            reports.push((job.tag, report));
        }
        reports
    }

    /// Ends the groups that are left and returns when none of their processes runs.
    fn settle(&mut self) -> Result<(), ReceiptError> {
        for group in &mut self.ending {
            group.end();
        }
        while !self.ending.is_empty() {
            self.sweep(&Sample::take()?)?;
            if !self.ending.is_empty() {
                std::thread::sleep(SETTLING);
            }
        }
        Ok(())
    }
}
