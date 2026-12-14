//! 5x5 program rules: which workout is next and what weight each lift gets.
//! Pure functions over the logged history; no I/O.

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
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Day {
    A,
    B,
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
    pub lifts: Vec<LiftLog>,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct PlannedLift {
    pub lift: Lift,
    pub weight_kg: f64,
    pub sets: u8,
    pub reps: u8,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Plan {
    pub day: Day,
    pub lifts: Vec<PlannedLift>,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct LiftSettings {
    pub start_kg: f64,
    pub increment_kg: f64,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Settings {
    pub lifts: BTreeMap<Lift, LiftSettings>,
    /// Training weekdays, 0 = Sunday (as JavaScript `Date.getDay`).
    pub days: Vec<u8>,
}

const ALL_LIFTS: [Lift; 5] = [
    Lift::Squat,
    Lift::Bench,
    Lift::Row,
    Lift::Ohp,
    Lift::Deadlift,
];
const BAR_KG: f64 = 20.0;
const PLATE_STEP_KG: f64 = 2.5;
const FAILS_BEFORE_DELOAD: u8 = 3;
const REPS: u8 = 5;

impl Lift {
    fn sets(self) -> u8 {
        if self == Lift::Deadlift { 1 } else { 5 }
    }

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

impl Day {
    pub fn lifts(self) -> [Lift; 3] {
        match self {
            Day::A => [Lift::Squat, Lift::Bench, Lift::Row],
            Day::B => [Lift::Squat, Lift::Ohp, Lift::Deadlift],
        }
    }
}

impl Workout {
    /// Rejects input that cannot come from a real session (trust boundary for the API).
    pub fn is_valid(&self) -> bool {
        !self.lifts.is_empty()
            && self.lifts.iter().all(|l| {
                self.day.lifts().contains(&l.lift)
                    && self.lifts.iter().filter(|o| o.lift == l.lift).count() == 1
                    && (0.0..=500.0).contains(&l.weight_kg)
                    && (1..=usize::from(l.lift.sets())).contains(&l.reps.len())
                    && l.reps.iter().all(|&r| r <= REPS)
            })
    }
}

/// True when every prescribed set was completed with full reps.
fn succeeded(log: &LiftLog) -> bool {
    log.reps.len() >= usize::from(log.lift.sets()) && log.reps.iter().all(|&r| r >= REPS)
}

/// 10 % lighter, rounded down to a plate step, never below the empty bar (or a lighter start weight).
fn deload(weight_kg: f64, start_kg: f64) -> f64 {
    ((weight_kg * 0.9 / PLATE_STEP_KG).floor() * PLATE_STEP_KG).max(BAR_KG.min(start_kg))
}

/// Weight to attempt next time for `lift`, replaying every logged session in order.
fn next_weight(lift: Lift, history: &[Workout], settings: &Settings) -> f64 {
    let cfg = settings.lift(lift);
    let mut weight = cfg.start_kg;
    let mut fails = 0;
    for log in history
        .iter()
        .flat_map(|w| &w.lifts)
        .filter(|l| l.lift == lift)
    {
        if succeeded(log) {
            weight = log.weight_kg + cfg.increment_kg;
            fails = 0;
        } else {
            fails += 1;
            weight = if fails >= FAILS_BEFORE_DELOAD {
                fails = 0;
                deload(log.weight_kg, cfg.start_kg)
            } else {
                log.weight_kg
            };
        }
    }
    weight
}

/// The recommended next workout, given history ordered oldest first.
pub fn next_workout(history: &[Workout], settings: &Settings) -> Plan {
    let day = match history.last() {
        Some(Workout { day: Day::A, .. }) => Day::B,
        _ => Day::A,
    };
    let lifts = day
        .lifts()
        .into_iter()
        .map(|lift| PlannedLift {
            lift,
            weight_kg: next_weight(lift, history, settings),
            sets: lift.sets(),
            reps: REPS,
        })
        .collect();
    Plan { day, lifts }
}

impl Plan {
    fn as_completed(&self) -> Workout {
        Workout {
            day: self.day,
            lifts: self
                .lifts
                .iter()
                .map(|l| LiftLog {
                    lift: l.lift,
                    weight_kg: l.weight_kg,
                    reps: vec![l.reps; usize::from(l.sets)],
                })
                .collect(),
        }
    }
}

/// The next `count` workouts, assuming each one is completed in full.
pub fn upcoming(history: &[Workout], settings: &Settings, count: usize) -> Vec<Plan> {
    let mut projected = history.to_vec();
    (0..count)
        .map(|_| {
            let plan = next_workout(&projected, settings);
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
            lifts: vec![LiftLog {
                lift,
                weight_kg,
                reps: reps.to_vec(),
            }],
        }
    }

    fn next_workout_default(history: &[Workout]) -> Plan {
        next_workout(history, &Settings::default())
    }

    fn weight_of(plan: &Plan, lift: Lift) -> f64 {
        plan.lifts
            .iter()
            .find(|l| l.lift == lift)
            .unwrap()
            .weight_kg
    }

    const FULL: [u8; 5] = [5; 5];
    const MISSED: [u8; 5] = [5, 5, 5, 4, 3];

    #[test]
    fn first_workout_is_a_with_empty_bar() {
        let plan = next_workout_default(&[]);
        assert_eq!(plan.day, Day::A);
        assert_eq!(
            plan.lifts,
            [Lift::Squat, Lift::Bench, Lift::Row].map(|lift| PlannedLift {
                lift,
                weight_kg: 20.0,
                sets: 5,
                reps: 5
            })
        );
    }

    #[test]
    fn days_alternate_and_b_has_deadlift_one_by_five() {
        let plan = next_workout_default(&[session(Day::A, Lift::Squat, 20.0, &FULL)]);
        assert_eq!(plan.day, Day::B);
        let dl = plan
            .lifts
            .iter()
            .find(|l| l.lift == Lift::Deadlift)
            .unwrap();
        assert_eq!((dl.weight_kg, dl.sets, dl.reps), (40.0, 1, 5));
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
                day: Day::A,
                lifts: vec![]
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
    }

    #[test]
    fn upcoming_projects_success_forward() {
        let plans = upcoming(
            &[session(Day::B, Lift::Squat, 60.0, &MISSED)],
            &Settings::default(),
            3,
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
}
