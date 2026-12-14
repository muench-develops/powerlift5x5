//! Program rules: which workout is next and what weight each set gets.
//! Pure functions over the logged history; no I/O.
//!
//! Two programs:
//! - `FiveByFive`: A = squat/bench/row 5x5, B = squat/OHP 5x5 + deadlift 1x5, alternating.
//!   Every full session adds the increment; 3 failed sessions in a row deload 10 %.
//! - `Madcow`: A (Mon) / B (Wed) / C (Fri), ramping sets in 12.5 % steps to a reference weight `W`.
//!   A: squat/bench/row 5x5 ramp to W. B: squat 4x5 (A's first three sets, third repeated),
//!   incline bench and deadlift 4x5 ramp to their own W. C: squat/bench/row 4x5 ramp, a triple at
//!   W + increment, a back-off 8 at the third set's weight. Squat/bench/row progress on C,
//!   incline/deadlift on B; 2 failed weeks in a row deload 10 %.
//!
//! A logged lift stores the reference weight `W` in `weight_kg`; set weights derive from it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Lift {
    Squat,
    Bench,
    Row,
    Ohp,
    Deadlift,
    Incline,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Day {
    A,
    B,
    C,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum Program {
    #[default]
    FiveByFive,
    Madcow,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct LiftLog {
    pub lift: Lift,
    pub weight_kg: f64,
    pub reps: Vec<u8>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Workout {
    pub day: Day,
    /// Missing in rows logged before programs existed: those were all `FiveByFive`.
    #[serde(default)]
    pub program: Program,
    pub lifts: Vec<LiftLog>,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct PlannedSet {
    pub weight_kg: f64,
    pub reps: u8,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct PlannedLift {
    pub lift: Lift,
    /// Reference weight `W`, logged back with the workout.
    pub weight_kg: f64,
    pub sets: Vec<PlannedSet>,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Plan {
    pub day: Day,
    pub program: Program,
    /// How much lighter than normal because of a long training break (0 = none).
    pub break_deload_pct: u8,
    pub lifts: Vec<PlannedLift>,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct LiftSettings {
    pub start_kg: f64,
    pub increment_kg: f64,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Settings {
    #[serde(default)]
    pub program: Program,
    pub lifts: BTreeMap<Lift, LiftSettings>,
    /// Training weekdays, 0 = Sunday (as JavaScript `Date.getDay`).
    pub days: Vec<u8>,
}

const ALL_LIFTS: [Lift; 6] = [
    Lift::Squat,
    Lift::Bench,
    Lift::Row,
    Lift::Ohp,
    Lift::Deadlift,
    Lift::Incline,
];
const BAR_KG: f64 = 20.0;
const PLATE_STEP_KG: f64 = 2.5;
const RAMP: [f64; 5] = [0.5, 0.625, 0.75, 0.875, 1.0];

impl Lift {
    fn default_settings(self) -> LiftSettings {
        if self == Lift::Deadlift {
            LiftSettings {
                start_kg: 40.0,
                increment_kg: 5.0,
            }
        } else {
            LiftSettings {
                start_kg: BAR_KG,
                increment_kg: 2.5,
            }
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            program: Program::default(),
            lifts: ALL_LIFTS.map(|l| (l, l.default_settings())).into(),
            days: vec![1, 3, 5],
        }
    }
}

impl Settings {
    fn lift(&self, lift: Lift) -> LiftSettings {
        self.lifts
            .get(&lift)
            .copied()
            .unwrap_or_else(|| lift.default_settings())
    }

    /// Fills in lifts added after these settings were saved, so every lift is editable.
    pub fn with_all_lifts(mut self) -> Self {
        for lift in ALL_LIFTS {
            self.lifts
                .entry(lift)
                .or_insert_with(|| lift.default_settings());
        }
        self
    }

    /// Trust boundary for `PUT /api/settings`.
    pub fn is_valid(&self) -> bool {
        self.lifts
            .values()
            .all(|l| (0.0..=500.0).contains(&l.start_kg) && (0.0..=50.0).contains(&l.increment_kg))
            && !self.days.is_empty()
            && self.days.len() <= 7
            && self.days.iter().all(|&d| d < 7)
    }
}

/// One set's target: fraction of `W`, how many increments on top, reps.
#[derive(Clone, Copy)]
struct SetRule {
    of_w: f64,
    plus_increments: f64,
    reps: u8,
}

const fn rule(of_w: f64, reps: u8) -> SetRule {
    SetRule {
        of_w,
        plus_increments: 0.0,
        reps,
    }
}

impl Program {
    fn days(self) -> &'static [Day] {
        match self {
            Program::FiveByFive => &[Day::A, Day::B],
            Program::Madcow => &[Day::A, Day::B, Day::C],
        }
    }

    pub fn lifts(self, day: Day) -> &'static [Lift] {
        use Lift::*;
        match (self, day) {
            (Program::FiveByFive, Day::A) => &[Squat, Bench, Row],
            (Program::FiveByFive, Day::B) => &[Squat, Ohp, Deadlift],
            (Program::FiveByFive, Day::C) => &[],
            (Program::Madcow, Day::A | Day::C) => &[Squat, Bench, Row],
            (Program::Madcow, Day::B) => &[Squat, Incline, Deadlift],
        }
    }

    fn sets(self, day: Day, lift: Lift) -> Vec<SetRule> {
        match (self, day, lift) {
            (Program::FiveByFive, _, Lift::Deadlift) => vec![rule(1.0, 5)],
            (Program::FiveByFive, ..) => vec![rule(1.0, 5); 5],
            (Program::Madcow, Day::A, _) => RAMP.map(|f| rule(f, 5)).into(),
            (Program::Madcow, Day::B, Lift::Squat) => {
                [0.5, 0.625, 0.75, 0.75].map(|f| rule(f, 5)).into()
            }
            (Program::Madcow, Day::B, _) => RAMP[1..].iter().map(|&f| rule(f, 5)).collect(),
            (Program::Madcow, Day::C, _) => {
                let mut sets: Vec<SetRule> = RAMP[..4].iter().map(|&f| rule(f, 5)).collect();
                sets.push(SetRule {
                    of_w: 1.0,
                    plus_increments: 1.0,
                    reps: 3,
                });
                sets.push(rule(0.75, 8));
                sets
            }
        }
    }

    /// Whether a session of `lift` on `day` moves its weight up or down.
    fn progresses_on(self, day: Day, lift: Lift) -> bool {
        match self {
            Program::FiveByFive => true,
            Program::Madcow => match lift {
                Lift::Incline | Lift::Deadlift => day == Day::B,
                _ => day == Day::C,
            },
        }
    }

    fn fails_before_deload(self) -> u8 {
        match self {
            Program::FiveByFive => 3,
            Program::Madcow => 2,
        }
    }
}

impl Workout {
    /// Rejects input that cannot come from a real session (trust boundary for the API).
    pub fn is_valid(&self) -> bool {
        let allowed = self.program.lifts(self.day);
        !self.lifts.is_empty()
            && self.lifts.iter().all(|l| {
                let targets = self.program.sets(self.day, l.lift);
                allowed.contains(&l.lift)
                    && self.lifts.iter().filter(|o| o.lift == l.lift).count() == 1
                    && (0.0..=500.0).contains(&l.weight_kg)
                    && (1..=targets.len()).contains(&l.reps.len())
                    && l.reps.iter().zip(&targets).all(|(&r, t)| r <= t.reps)
            })
    }
}

/// True when every prescribed set was completed with its full reps.
fn succeeded(log: &LiftLog, targets: &[SetRule]) -> bool {
    log.reps.len() >= targets.len() && log.reps.iter().zip(targets).all(|(&r, t)| r >= t.reps)
}

fn floor_kg(start_kg: f64) -> f64 {
    BAR_KG.min(start_kg)
}

/// 10 % lighter, rounded down to a plate step, never below the empty bar (or a lighter start weight).
fn deload(weight_kg: f64, start_kg: f64) -> f64 {
    ((weight_kg * 0.9 / PLATE_STEP_KG).floor() * PLATE_STEP_KG).max(floor_kg(start_kg))
}

/// 10 % per full week off beyond the first, from two weeks on, at most 30 %.
fn break_deload_pct(days_off: f64) -> u8 {
    let weeks = (days_off / 7.0).floor();
    if weeks < 2.0 {
        0
    } else {
        ((weeks - 1.0) * 10.0).min(30.0) as u8
    }
}

/// Reference weight `W` for `lift`, replaying the sessions of `program` in order.
fn next_weight(program: Program, lift: Lift, history: &[Workout], settings: &Settings) -> f64 {
    let cfg = settings.lift(lift);
    let mut weight = cfg.start_kg;
    let mut fails = 0;
    for w in history.iter().filter(|w| w.program == program) {
        if !program.progresses_on(w.day, lift) {
            continue;
        }
        for log in w.lifts.iter().filter(|l| l.lift == lift) {
            if succeeded(log, &program.sets(w.day, lift)) {
                weight = log.weight_kg + cfg.increment_kg;
                fails = 0;
            } else {
                fails += 1;
                weight = if fails >= program.fails_before_deload() {
                    fails = 0;
                    deload(log.weight_kg, cfg.start_kg)
                } else {
                    log.weight_kg
                };
            }
        }
    }
    weight
}

fn plan_lift(program: Program, day: Day, lift: Lift, w: f64, cfg: LiftSettings) -> PlannedLift {
    let sets = program
        .sets(day, lift)
        .into_iter()
        .map(|r| {
            let raw = w * r.of_w + r.plus_increments * cfg.increment_kg;
            // Ramp sets snap to the nearest plate step; top sets keep the exact progression weight.
            let weight_kg = if r.of_w < 1.0 {
                ((raw / PLATE_STEP_KG).round() * PLATE_STEP_KG).max(floor_kg(cfg.start_kg))
            } else {
                raw
            };
            PlannedSet {
                weight_kg,
                reps: r.reps,
            }
        })
        .collect();
    PlannedLift {
        lift,
        weight_kg: w,
        sets,
    }
}

/// The recommended next workout of the selected program, given history ordered oldest first.
// shortcut: switching programs starts the new one from the start weights, ignoring the old one's history; seed from it if users switch often.
pub fn next_workout(history: &[Workout], settings: &Settings) -> Plan {
    plan_next(history, settings, 0)
}

fn plan_next(history: &[Workout], settings: &Settings, break_deload_pct: u8) -> Plan {
    let program = settings.program;
    let days = program.days();
    let day = history
        .iter()
        .rev()
        .find(|w| w.program == program)
        .and_then(|w| days.iter().position(|&d| d == w.day))
        .map_or(days[0], |i| days[(i + 1) % days.len()]);
    let lifts = program
        .lifts(day)
        .iter()
        .map(|&lift| {
            let cfg = settings.lift(lift);
            let mut w = next_weight(program, lift, history, settings);
            if break_deload_pct > 0 {
                let kept = 1.0 - f64::from(break_deload_pct) / 100.0;
                w = ((w * kept / PLATE_STEP_KG).floor() * PLATE_STEP_KG)
                    .max(floor_kg(cfg.start_kg));
            }
            plan_lift(program, day, lift, w, cfg)
        })
        .collect();
    Plan {
        day,
        program,
        break_deload_pct,
        lifts,
    }
}

impl Plan {
    fn as_completed(&self) -> Workout {
        Workout {
            day: self.day,
            program: self.program,
            lifts: self
                .lifts
                .iter()
                .map(|l| LiftLog {
                    lift: l.lift,
                    weight_kg: l.weight_kg,
                    reps: l.sets.iter().map(|s| s.reps).collect(),
                })
                .collect(),
        }
    }
}

/// The next `count` workouts, assuming each one is completed in full.
/// `days_off` since the last logged workout lightens the first one after a long break.
pub fn upcoming(
    history: &[Workout],
    settings: &Settings,
    count: usize,
    days_off: f64,
) -> Vec<Plan> {
    let first_pct = if history.is_empty() {
        0
    } else {
        break_deload_pct(days_off)
    };
    let mut projected = history.to_vec();
    (0..count)
        .map(|i| {
            let plan = plan_next(&projected, settings, if i == 0 { first_pct } else { 0 });
            projected.push(plan.as_completed());
            plan
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(day: Day, lift: Lift, weight_kg: f64, reps: &[u8]) -> Workout {
        Workout {
            day,
            program: Program::FiveByFive,
            lifts: vec![LiftLog {
                lift,
                weight_kg,
                reps: reps.to_vec(),
            }],
        }
    }

    fn madcow(day: Day, lift: Lift, weight_kg: f64, reps: &[u8]) -> Workout {
        Workout {
            program: Program::Madcow,
            ..session(day, lift, weight_kg, reps)
        }
    }

    fn madcow_settings() -> Settings {
        Settings {
            program: Program::Madcow,
            ..Default::default()
        }
    }

    fn next_workout_default(history: &[Workout]) -> Plan {
        next_workout(history, &Settings::default())
    }

    fn lift_of(plan: &Plan, lift: Lift) -> &PlannedLift {
        plan.lifts.iter().find(|l| l.lift == lift).unwrap()
    }

    fn weight_of(plan: &Plan, lift: Lift) -> f64 {
        lift_of(plan, lift).weight_kg
    }

    fn set_weights(plan: &Plan, lift: Lift) -> Vec<(f64, u8)> {
        lift_of(plan, lift)
            .sets
            .iter()
            .map(|s| (s.weight_kg, s.reps))
            .collect()
    }

    const FULL: [u8; 5] = [5; 5];
    const MISSED: [u8; 5] = [5, 5, 5, 4, 3];

    #[test]
    fn first_workout_is_a_with_empty_bar() {
        let plan = next_workout_default(&[]);
        assert_eq!(plan.day, Day::A);
        assert_eq!(
            plan.lifts.iter().map(|l| l.lift).collect::<Vec<_>>(),
            [Lift::Squat, Lift::Bench, Lift::Row]
        );
        for l in &plan.lifts {
            assert_eq!(set_weights(&plan, l.lift), vec![(20.0, 5); 5]);
        }
    }

    #[test]
    fn days_alternate_and_b_has_deadlift_one_by_five() {
        let plan = next_workout_default(&[session(Day::A, Lift::Squat, 20.0, &FULL)]);
        assert_eq!(plan.day, Day::B);
        assert_eq!(set_weights(&plan, Lift::Deadlift), [(40.0, 5)]);
        assert_eq!(
            next_workout_default(&[session(Day::B, Lift::Squat, 20.0, &FULL)]).day,
            Day::A
        );
    }

    #[test]
    fn success_adds_increment() {
        let history = [
            session(Day::B, Lift::Deadlift, 100.0, &[5]),
            session(Day::A, Lift::Squat, 60.0, &FULL),
        ];
        let plan = next_workout_default(&history);
        assert_eq!(weight_of(&plan, Lift::Squat), 62.5);
        assert_eq!(weight_of(&plan, Lift::Deadlift), 105.0);
    }

    #[test]
    fn failure_repeats_weight() {
        let plan = next_workout_default(&[session(Day::B, Lift::Squat, 60.0, &MISSED)]);
        assert_eq!(weight_of(&plan, Lift::Squat), 60.0);
    }

    #[test]
    fn missing_sets_count_as_failure() {
        let plan = next_workout_default(&[session(Day::B, Lift::Squat, 60.0, &[5, 5, 5])]);
        assert_eq!(weight_of(&plan, Lift::Squat), 60.0);
    }

    #[test]
    fn three_failures_in_a_row_deload_ten_percent_rounded_down() {
        let history = [
            session(Day::A, Lift::Squat, 60.0, &MISSED),
            session(Day::B, Lift::Squat, 60.0, &MISSED),
            session(Day::A, Lift::Squat, 60.0, &MISSED),
        ];
        assert_eq!(
            weight_of(&next_workout_default(&history), Lift::Squat),
            52.5
        );
    }

    #[test]
    fn success_resets_failure_streak() {
        let history = [
            session(Day::A, Lift::Squat, 60.0, &MISSED),
            session(Day::B, Lift::Squat, 60.0, &MISSED),
            session(Day::A, Lift::Squat, 60.0, &FULL),
            session(Day::B, Lift::Squat, 62.5, &MISSED),
        ];
        assert_eq!(
            weight_of(&next_workout_default(&history), Lift::Squat),
            62.5
        );
    }

    #[test]
    fn validation_rejects_impossible_sessions() {
        assert!(session(Day::A, Lift::Squat, 60.0, &FULL).is_valid());
        assert!(
            !Workout {
                lifts: vec![],
                ..session(Day::A, Lift::Squat, 60.0, &FULL)
            }
            .is_valid()
        );
        assert!(!session(Day::A, Lift::Deadlift, 60.0, &[5]).is_valid());
        assert!(!session(Day::A, Lift::Squat, -1.0, &FULL).is_valid());
        assert!(!session(Day::A, Lift::Squat, f64::NAN, &FULL).is_valid());
        assert!(!session(Day::A, Lift::Squat, 60.0, &[5, 5, 5, 5, 5, 5]).is_valid());
        assert!(!session(Day::A, Lift::Squat, 60.0, &[6]).is_valid());
        let mut twice = session(Day::A, Lift::Squat, 60.0, &FULL);
        twice.lifts.push(twice.lifts[0].clone());
        assert!(!twice.is_valid());
        assert!(!session(Day::A, Lift::Squat, 60.0, &[]).is_valid());
        assert!(!session(Day::C, Lift::Squat, 60.0, &FULL).is_valid());
    }

    #[test]
    fn upcoming_projects_success_forward() {
        let plans = upcoming(
            &[session(Day::B, Lift::Squat, 60.0, &MISSED)],
            &Settings::default(),
            3,
            0.0,
        );
        assert_eq!(
            plans.iter().map(|p| p.day).collect::<Vec<_>>(),
            [Day::A, Day::B, Day::A]
        );
        assert_eq!(
            plans
                .iter()
                .map(|p| weight_of(p, Lift::Squat))
                .collect::<Vec<_>>(),
            [60.0, 62.5, 65.0]
        );
        assert_eq!(weight_of(&plans[1], Lift::Deadlift), 40.0);
    }

    #[test]
    fn settings_change_start_weight_and_increment() {
        let mut settings = Settings::default();
        settings.lifts.insert(
            Lift::Squat,
            LiftSettings {
                start_kg: 60.0,
                increment_kg: 5.0,
            },
        );
        assert_eq!(weight_of(&next_workout(&[], &settings), Lift::Squat), 60.0);
        let history = [session(Day::B, Lift::Squat, 60.0, &FULL)];
        assert_eq!(
            weight_of(&next_workout(&history, &settings), Lift::Squat),
            65.0
        );
    }

    #[test]
    fn settings_validation() {
        assert!(Settings::default().is_valid());
        for days in [vec![], vec![7]] {
            assert!(
                !Settings {
                    days,
                    ..Default::default()
                }
                .is_valid()
            );
        }
        let mut bad = Settings::default();
        bad.lifts.insert(
            Lift::Row,
            LiftSettings {
                start_kg: f64::NAN,
                increment_kg: 2.5,
            },
        );
        assert!(!bad.is_valid());
    }

    #[test]
    fn deload_never_goes_below_empty_bar() {
        assert_eq!(deload(20.0, 20.0), 20.0);
        assert_eq!(deload(15.0, 15.0), 15.0);
    }

    #[test]
    fn json_from_before_programs_still_loads_as_five_by_five() {
        let old: Workout = serde_json::from_str(
            r#"{"day":"A","lifts":[{"lift":"squat","weight_kg":60,"reps":[5,5,5,5,5]}]}"#,
        )
        .unwrap();
        assert_eq!(old.program, Program::FiveByFive);
        assert_eq!(weight_of(&next_workout_default(&[old]), Lift::Squat), 62.5);

        let settings: Settings = serde_json::from_str(
            r#"{"lifts":{"squat":{"start_kg":40,"increment_kg":2.5}},"days":[2,4]}"#,
        )
        .unwrap();
        assert_eq!(settings.program, Program::FiveByFive);
        let settings = settings.with_all_lifts();
        assert_eq!(settings.lifts.len(), ALL_LIFTS.len());
        assert_eq!(settings.lifts[&Lift::Squat].start_kg, 40.0);
    }

    #[test]
    fn madcow_cycles_a_b_c_with_ramps() {
        let mut s = madcow_settings();
        s.lifts.insert(
            Lift::Squat,
            LiftSettings {
                start_kg: 100.0,
                increment_kg: 2.5,
            },
        );
        let plans = upcoming(&[], &s, 3, 0.0);
        assert_eq!(
            plans.iter().map(|p| p.day).collect::<Vec<_>>(),
            [Day::A, Day::B, Day::C]
        );
        assert_eq!(
            set_weights(&plans[0], Lift::Squat),
            [(50.0, 5), (62.5, 5), (75.0, 5), (87.5, 5), (100.0, 5)]
        );
        assert_eq!(
            set_weights(&plans[1], Lift::Squat),
            [(50.0, 5), (62.5, 5), (75.0, 5), (75.0, 5)]
        );
        assert_eq!(
            set_weights(&plans[2], Lift::Squat),
            [
                (50.0, 5),
                (62.5, 5),
                (75.0, 5),
                (87.5, 5),
                (102.5, 3),
                (75.0, 8)
            ]
        );
        assert_eq!(
            plans[1].lifts.iter().map(|l| l.lift).collect::<Vec<_>>(),
            [Lift::Squat, Lift::Incline, Lift::Deadlift]
        );
    }

    #[test]
    fn madcow_progresses_weekly_on_friday_and_wednesday() {
        let history = [
            madcow(Day::A, Lift::Squat, 100.0, &FULL),
            madcow(Day::B, Lift::Deadlift, 100.0, &[5, 5, 5, 5]),
            madcow(Day::C, Lift::Squat, 100.0, &[5, 5, 5, 5, 3, 8]),
        ];
        let plans = upcoming(&history, &madcow_settings(), 2, 0.0);
        assert_eq!(plans[0].day, Day::A);
        assert_eq!(weight_of(&plans[0], Lift::Squat), 102.5);
        assert_eq!(weight_of(&plans[1], Lift::Deadlift), 105.0);
    }

    #[test]
    fn madcow_monday_does_not_move_the_weight_and_two_missed_fridays_deload() {
        let missed_triple = [5, 5, 5, 5, 2, 8];
        let history = [
            madcow(Day::A, Lift::Squat, 100.0, &FULL),
            madcow(Day::C, Lift::Squat, 100.0, &missed_triple),
        ];
        assert_eq!(
            weight_of(&next_workout(&history, &madcow_settings()), Lift::Squat),
            100.0
        );
        let history = [
            madcow(Day::C, Lift::Squat, 100.0, &missed_triple),
            madcow(Day::C, Lift::Squat, 100.0, &missed_triple),
        ];
        assert_eq!(
            weight_of(&next_workout(&history, &madcow_settings()), Lift::Squat),
            90.0
        );
    }

    #[test]
    fn madcow_validation_allows_its_own_rep_targets_only() {
        assert!(madcow(Day::C, Lift::Squat, 100.0, &[5, 5, 5, 5, 3, 8]).is_valid());
        assert!(!madcow(Day::C, Lift::Squat, 100.0, &[5, 5, 5, 5, 3, 9]).is_valid());
        assert!(!madcow(Day::A, Lift::Squat, 100.0, &[5, 5, 5, 5, 5, 5]).is_valid());
        assert!(madcow(Day::B, Lift::Incline, 40.0, &[5, 5, 5, 5]).is_valid());
        assert!(!session(Day::B, Lift::Incline, 40.0, &[5]).is_valid());
    }

    #[test]
    fn long_break_deloads_only_the_next_workout() {
        let history = [session(Day::A, Lift::Squat, 60.0, &FULL)];
        let squat_after = |days_off: f64| {
            let plans = upcoming(&history, &Settings::default(), 2, days_off);
            (
                plans[0].break_deload_pct,
                weight_of(&plans[0], Lift::Squat),
                weight_of(&plans[1], Lift::Squat),
            )
        };
        assert_eq!(squat_after(13.0), (0, 62.5, 65.0));
        assert_eq!(squat_after(14.0), (10, 55.0, 57.5));
        assert_eq!(squat_after(21.0), (20, 50.0, 52.5));
        assert_eq!(squat_after(200.0), (30, 42.5, 45.0));
        let plan = &upcoming(&[], &Settings::default(), 1, 200.0)[0];
        assert_eq!(plan.break_deload_pct, 0);
        assert_eq!(set_weights(plan, Lift::Squat)[0], (20.0, 5));
    }

    #[test]
    fn programs_do_not_mix_histories() {
        let history = [session(Day::A, Lift::Squat, 60.0, &FULL)];
        let plan = next_workout(&history, &madcow_settings());
        assert_eq!(plan.day, Day::A);
        assert_eq!(weight_of(&plan, Lift::Squat), 20.0);
    }
}
