//! Ordered first-contact witness. No arbitrary service runs in this probe.
use super::*;
use std::time::Instant;

const SYNC: u32 = 0x0400_0180;
const FIFO: u32 = 0x0400_0184;
const SEND: u32 = 0x0400_0188;
const RECEIVE: u32 = 0x0410_0000;
const IF: u32 = 0x0400_0214;
const READY: u32 = 1 << 18;

#[derive(Debug, PartialEq, Eq)]
enum Fault {
    Timeout { deadline: u64, next: usize },
    Order(usize),
    MissingIrq(usize),
    Payload(usize),
    UnknownService(u32),
}

// Each direction has a single outstanding word. Unlike a FIFO replay, the
// witness requires the software to observe and acknowledge the interrupt before
// taking that word. This is a startup protocol, not a general DS bus rule.
struct Dialogue {
    expected: [u32; 2],
    ticks: [u64; 6],
    next: usize,
    pending: bool,
    deadline: u64,
}

impl Dialogue {
    fn new(expected: [u32; 2], deadline: u64) -> Self {
        Self {
            expected,
            ticks: [0; 6],
            next: 0,
            pending: false,
            deadline,
        }
    }

    fn check(&self, cycle: u64) -> Result<(), Fault> {
        if self.next < 6 && cycle >= self.deadline {
            return Err(Fault::Timeout {
                deadline: self.deadline,
                next: self.next,
            });
        }
        Ok(())
    }

    fn observe(&mut self, e: &IoEvent) -> Result<(), Fault> {
        self.check(e.cycle)?;
        let i = self.next;
        if e.addr == IF && e.value & READY != 0 {
            if !e.write {
                if i == 1 && !e.nine || i == 4 && e.nine {
                    self.pending = true;
                }
                return Ok(());
            }
        } else if !matches!(e.addr, SEND | RECEIVE) {
            return Ok(());
        }
        if i >= 6 || (i > 0 && self.ticks[i - 1] > e.cycle) || e.width != 4 {
            return Err(Fault::Order(i));
        }
        let request = i < 3;
        let expected = [
            (request, SEND, true),
            (!request, IF, true),
            (!request, RECEIVE, false),
        ][i % 3];
        if (e.nine, e.addr, e.write) != expected {
            return Err(Fault::Order(i));
        }
        if e.addr == IF {
            if !self.pending || e.value != READY {
                return Err(Fault::MissingIrq(i));
            }
            self.pending = false;
        } else if e.value != self.expected[i / 3] {
            if e.addr == SEND {
                return Err(Fault::UnknownService(e.value));
            }
            return Err(Fault::Payload(i));
        }
        self.ticks[i] = e.cycle;
        self.next += 1;
        Ok(())
    }
}

const WORDS: [u32; 2] = [0x72, 0x93];

fn exercise(delay: u32, answer: Option<u32>, timer: bool) -> Result<[u64; 6], Fault> {
    // Both CPUs poll IF. Only acknowledge the receive bit, even if a timer
    // also expired. ARM7 introduces a controlled delay before returning a word.
    let poll = [
        0xe594_2214, // ldr r2,[r4,#0x214]
        0xe112_0005, // tst r2,r5
        0x0aff_fffc, // beq poll
        0xe584_5214, // str r5,[r4,#0x214]
        0xe598_6000, // ldr r6,[r8]
    ];
    let send = 0xe584_1188;
    let arm9 = [&[send][..], &poll, &[HALT]].concat();
    let arm7 = [
        &poll[..],
        &[
            0xef03_0000,
            if answer.is_some() { send } else { HALT },
            HALT,
        ],
    ]
    .concat();
    let mut m = system(&arm9, &arm7, false);
    for r in [&mut m.a.cpu.r, &mut m.b.cpu.r] {
        r[4] = 0x0400_0000;
        r[5] = READY;
        r[8] = RECEIVE;
    }
    m.a.cpu.r[1] = WORDS[0];
    m.b.cpu.r[1] = answer.unwrap_or_default();
    m.b.cpu.r[0] = delay;
    m.hw.write::<true, 2>(FIFO, 0x8400, false);
    m.hw.write::<false, 2>(FIFO, 0x8400, false);
    if timer {
        // The overflow becomes visible at the same cycle as ARM9's send.
        m.hw.write::<false, 4>(0x0400_0100, 0x00c0_ffff, false);
        m.hw.advance(1);
        m.hw.write::<false, 2>(0x0400_0102, 0, false);
    }
    let start = m.cycles();
    m.trace_io(512, 0, 0);
    m.set_precise_bus(true);
    let mut dialogue = Dialogue::new(WORDS, start + 256);
    let mut cursor = 0;
    let now = Instant::now();
    while dialogue.next != 6 {
        dialogue.check(m.cycles())?;
        m.interval(1).unwrap();
        while cursor < m.events().len() {
            let e = &m.events()[cursor];
            if timer && !e.nine && e.addr == IF && !e.write {
                assert_eq!(e.value, READY | 8);
            }
            dialogue.observe(e)?;
            cursor += 1;
        }
    }
    assert_eq!([m.b.cpu.r[6], m.a.cpu.r[6]], WORDS);
    assert_eq!(m.hw.irq_flags, [0, if timer { 8 } else { 0 }]);
    println!(
        "ipc delay={delay} timer={timer} elapsed_ns={} cycles={} ins={:?}",
        now.elapsed().as_nanos(),
        m.cycles() - start,
        m.cores().map(|c| c.instructions)
    );
    Ok(dialogue.ticks.map(|t| t - start))
}

#[test]
fn busproof_delayed_reply_and_coincident_timer_keep_acknowledgements_in_order() {
    let fast = exercise(1, Some(WORDS[1]), false).unwrap();
    let delayed = exercise(13, Some(WORDS[1]), false).unwrap();
    assert_eq!(&fast[..3], &delayed[..3]);
    assert_eq!(delayed[3] - fast[3], 48);
    assert!(delayed[5] > fast[5]);
    assert_eq!(exercise(13, Some(WORDS[1]), true).unwrap(), delayed);
}

#[test]
fn busproof_missing_reply_expires_and_an_unknown_service_is_identified() {
    for answer in [None, Some(WORDS[1])] {
        let delay = if answer.is_none() { 1 } else { 80 };
        assert_eq!(
            exercise(delay, answer, false),
            Err(Fault::Timeout {
                deadline: 256,
                next: 3
            })
        );
    }
    assert_eq!(
        exercise(1, Some(0x43), false),
        Err(Fault::UnknownService(0x43))
    );
}

#[test]
fn busproof_receive_requires_a_prior_irq_ack_and_exact_word() {
    let mut d = Dialogue::new(WORDS, 16);
    let mut e = IoEvent {
        nine: true,
        cycle: 0,
        pc: 0,
        addr: SEND,
        value: WORDS[0],
        width: 4,
        write: true,
    };
    d.observe(&e).unwrap();
    assert_eq!(d.observe(&e), Err(Fault::Order(1)));
    e.nine = false;
    e.cycle = 1;
    e.addr = IF;
    e.value = READY;
    assert_eq!(d.observe(&e), Err(Fault::MissingIrq(1)));
    e.write = false;
    d.observe(&e).unwrap();
    e.write = true;
    d.observe(&e).unwrap();
    assert_eq!(d.observe(&e), Err(Fault::Order(2)));
    e.addr = RECEIVE;
    e.write = false;
    assert_eq!(d.observe(&e), Err(Fault::Payload(2)));
    e.value = WORDS[0];
    e.cycle = 16;
    assert_eq!(
        d.observe(&e),
        Err(Fault::Timeout {
            deadline: 16,
            next: 2
        })
    );
}

// Reconstruct each endpoint's latch and the single outstanding FIFO direction
// independently of the hardware implementation. The transferred commands remain
// opaque. Only the two locally observed sends can supply expected payloads.
fn verify_boot(m: &Machine, words: Option<[u32; 2]>) -> [u32; 2] {
    let mut latch = [0u32; 2];
    let mut observed = [None; 2];
    let mut configured = [false; 2];
    let mut cleared = [false; 2];
    let mut answers = 0;
    let mut polls = 0;
    let mut seeded = false;
    let mut timers = [0; 2];
    let mut enabled = [false; 2];
    let mut masked_in = [false; 2];
    let mut d = Dialogue::new(words.unwrap_or_default(), m.cycles());
    for (index, e) in m.events().iter().enumerate() {
        let p = usize::from(!e.nine);
        match e.addr {
            IF if d.next == 0 && e.write && e.value & READY != 0 => {
                // One stale request clear per endpoint during initialization.
                // Neither clear can acknowledge a future FIFO transfer.
                assert!(configured[p] && !cleared[p] && e.width == 4 && e.value == READY);
                cleared[p] = true;
                continue;
            }
            SYNC => {
                assert_eq!(e.width, 2);
                assert!(cleared[p]);
                if !e.write {
                    polls += 1;
                    assert!(
                        e.value == (latch[p] << 8) | latch[p ^ 1],
                        "sync read {index}"
                    );
                    observed[p] = Some(latch[p ^ 1]);
                    continue;
                }
                let value = (e.value >> 8) & 15;
                if e.nine {
                    assert!(
                        answers < 8
                            && value == 7 - answers
                            && observed[0] == Some(value)
                            && value == latch[1],
                        "sync echo {index}"
                    );
                    answers += 1;
                } else if !seeded {
                    assert!(value == 8);
                    seeded = true;
                } else if value != latch[1] {
                    assert!(
                        value + 1 == latch[1] && (value == 7 || observed[1] == Some(latch[1])),
                        "sync step {index}"
                    );
                }
                latch[p] = value;
            }
            FIFO => {
                assert_eq!(e.width, 2);
                if e.write {
                    assert!(!configured[p] && e.value & 0x8408 == 0x8408);
                    configured[p] = true;
                } else {
                    let tx = matches!((p, d.next), (0, 1 | 2) | (1, 4 | 5));
                    let rx = matches!((p, d.next), (1, 1 | 2) | (0, 4 | 5));
                    let expected = 0x8400 | u32::from(!tx) | (u32::from(!rx) << 8);
                    assert!(e.value == expected, "fifo status {index}");
                }
            }
            0x0400_0208 if e.write => enabled[p] = e.value & 1 != 0,
            0x0400_0210 if e.write => masked_in[p] = e.value & READY != 0,
            IF if !e.write && e.value & READY != 0 => {
                assert!(
                    enabled[p] && masked_in[p],
                    "masked receive at access {index}"
                );
            }
            SEND | RECEIVE => {
                assert!(answers == 8 && observed[1] == Some(0) && configured == [true; 2]);
                if words.is_none() && e.addr == SEND && e.write && matches!(d.next, 0 | 3) {
                    d.expected[d.next / 3] = e.value;
                }
            }
            0x0400_0100..=0x0400_010f => timers[p] += 1,
            _ => {}
        }
        assert!(
            d.observe(e).is_ok(),
            "dialogue step {} at access {index}",
            d.next
        );
    }
    d.check(m.cycles()).expect("first IPC exchange incomplete");
    assert_eq!(answers, 8);
    assert_eq!(timers, [0, 39]);
    println!(
        "sync_echoes={answers} polls={polls} fifo_steps={} timer_accesses={timers:?} elapsed_cycles={}",
        d.next,
        d.ticks[5] - d.ticks[0]
    );
    d.expected
}

#[test]
#[ignore = "explicit local EU image and independent SHA-256"]
fn private_eu_dialogue() {
    let path = std::env::var_os("SKY_IPC_IMAGE").unwrap();
    let sha = std::env::var("SKY_IPC_SHA").unwrap();
    let mut reference = None;
    for precise in [false, true] {
        let mut baseline = None;
        for traced in [true, false] {
            let cart = Cartridge::open(std::path::Path::new(&path), &sha).unwrap();
            let mut m = Machine::new(cart);
            m.set_precise_bus(precise);
            if traced {
                m.trace_io(200_000, 0, 5);
            }
            let start = Instant::now();
            for _ in 0..6 {
                assert!(m.frame(0, None, false).is_ok());
            }
            let elapsed = start.elapsed();
            let states = m.cores();
            assert_eq!(m.cycles(), 6 * 560190);
            println!(
                "precise={precise} trace={traced} elapsed_us={} events={} ins={:?} interrupts={:?}",
                elapsed.as_micros(),
                m.events().len(),
                states.map(|s| s.instructions),
                states.map(|s| s.interrupts)
            );
            let end = states.map(|s| {
                (
                    s.regs,
                    s.cpsr,
                    s.instructions,
                    s.interrupts,
                    s.flags,
                    s.mask,
                    s.sleep,
                )
            });
            if traced {
                assert!(m.events().len() < 200_000);
                reference = Some(verify_boot(&m, reference));
                baseline = Some(end);
            } else {
                assert!(baseline == Some(end), "translation divergence");
            }
        }
    }
}
