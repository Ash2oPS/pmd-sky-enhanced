//! Both streams use one slot lock and one ordered writer. Automatic points
//! can be superseded under load. A native request must never be dropped.
use super::{AutoStatus, Failure, Result, SaveImage, Slot};
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError};
use std::thread::{self, JoinHandle};

const CAPACITY: usize = 2;

type Prepare = Box<dyn FnOnce() -> Option<(SaveImage, Vec<u8>)> + Send>;

enum Request {
    Native {
        image: SaveImage,
        revision: u64,
        details: Vec<u8>,
    },
    Automatic {
        prepare: Prepare,
        event: u64,
    },
}

enum Receipt {
    Native { generation: u64, revision: u64 },
    Automatic { event: u64, success: bool },
}

pub(super) struct Writer {
    send: Option<SyncSender<Request>>,
    receive: Receiver<Result<Receipt>>,
    join: Option<JoinHandle<()>>,
    deferred: Option<Request>,
    failed: bool,
    pub pending: usize,
    pub generation: u64,
    pub confirmed: u64,
    pub status: AutoStatus,
    pub event: u64,
}

impl Writer {
    pub fn new(mut slot: Slot, generation: u64, revision: u64) -> Result<Self> {
        let (send, queue) = mpsc::sync_channel::<Request>(CAPACITY);
        let (done, receive) = mpsc::channel();
        let join = thread::Builder::new()
            .name("sky-save".into())
            .spawn(move || {
                let mut head = generation;
                for request in queue {
                    let result = match request {
                        Request::Native {
                            image,
                            revision,
                            details,
                        } => slot
                            .commit_with_details(&image, &details)
                            .map(|generation| {
                                head = generation;
                                Receipt::Native {
                                    generation,
                                    revision,
                                }
                            }),
                        Request::Automatic { prepare, event } => {
                            // Preparation owns only its private inputs, never the slot.
                            // A failed capture cannot poison later native publications.
                            let prepared =
                                std::panic::catch_unwind(std::panic::AssertUnwindSafe(prepare))
                                    .ok()
                                    .flatten();
                            let success = prepared.is_some_and(|(image, details)| {
                                slot.commit_automatic(&image, &details, head).is_ok()
                            });
                            Ok(Receipt::Automatic { event, success })
                        }
                    };
                    let success = result.is_ok();
                    if done.send(result.map_err(Failure::Storage)).is_err() || !success {
                        break;
                    }
                }
            })
            .map_err(|_| Failure::Worker)?;
        Ok(Self {
            send: Some(send),
            receive,
            join: Some(join),
            deferred: None,
            pending: 0,
            failed: false,
            generation,
            confirmed: revision,
            status: AutoStatus::Idle,
            event: 0,
        })
    }

    pub fn notice(&mut self, status: AutoStatus) {
        self.event = self.event.wrapping_add(1);
        self.status = status;
    }

    pub fn check(&mut self, wait: bool) -> Result<()> {
        if self.failed {
            return Err(Failure::Worker);
        }
        while self.pending != 0 {
            let reply = if wait {
                self.receive.recv().unwrap_or(Err(Failure::Worker))
            } else {
                match self.receive.try_recv() {
                    Ok(x) => x,
                    Err(TryRecvError::Empty) => return Ok(()),
                    Err(TryRecvError::Disconnected) => Err(Failure::Worker),
                }
            };
            self.pending -= 1;
            match reply {
                Ok(Receipt::Native {
                    generation,
                    revision,
                }) if Some(generation) == self.generation.checked_add(1) => {
                    self.generation = generation;
                    self.confirmed = revision;
                }
                Ok(Receipt::Automatic { event, success }) => {
                    // A late completion cannot hide a newer pending save.
                    if self.event == event {
                        self.notice(if success {
                            AutoStatus::Saved
                        } else {
                            AutoStatus::Failed
                        });
                    }
                }
                Ok(_) => {
                    self.failed = true;
                    return Err(Failure::WrongSession);
                }
                Err(e) => {
                    self.failed = true;
                    if self.status == AutoStatus::Saving {
                        self.notice(AutoStatus::Failed);
                    }
                    return Err(e);
                }
            }
            if self.pending == 0
                && let Some(next) = self.deferred.take()
            {
                self.enqueue(next)?;
            }
        }
        Ok(())
    }

    fn enqueue(&mut self, request: Request) -> Result<()> {
        // Outstanding requests include completed but uncollected receipts.
        // Limiting their count also bounds both channels.
        self.send
            .as_ref()
            .ok_or(Failure::Worker)?
            .try_send(request)
            .map_err(|_| Failure::Worker)?;
        self.pending += 1;
        Ok(())
    }

    pub fn publish(&mut self, image: SaveImage, revision: u64, details: Vec<u8>) -> Result<()> {
        // Never start obsolete serialization in front of a manual request,
        // or let it run afterwards with the wrong parent generation.
        if self.deferred.take().is_some() {
            self.notice(AutoStatus::Idle);
        }
        // Backpressure is allowed only at this completed native save boundary.
        self.check(self.pending >= CAPACITY)?;
        self.enqueue(Request::Native {
            image,
            revision,
            details,
        })
    }

    pub fn automatic(&mut self, prepare: Prepare) -> Result<()> {
        self.check(false)?;
        self.notice(AutoStatus::Saving);
        let request = Request::Automatic {
            prepare,
            event: self.event,
        };
        // One active preparation, one replaceable candidate. Keep a queue
        // position free for an immediately following native publication.
        if self.pending != 0 {
            self.deferred = Some(request);
            return Ok(());
        }
        self.enqueue(request)
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        if self.deferred.is_some() {
            let _ = self.check(true);
        }
        drop(self.send.take());
        if let Some(worker) = self.join.take() {
            let _ = worker.join();
        }
    }
}
