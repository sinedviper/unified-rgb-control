//! Fan curves, and which of them are safe.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    /// Of the processor, in degrees Celsius.
    pub temperature: u8,
    /// Percent.
    pub speed: u8,
}

/// Between the points the speed changes evenly.
pub type Curve = [Point; 4];
/// One for each of `HEADERS`.
pub type Curves = [Curve; HEADERS.len()];

pub struct Header {
    pub name: &'static str,
    /// The number MSI Center has for it.
    pub id: u8,
    pub min_speed: u8,
    /// Cools the processor, so it has to reach full speed in time.
    pub is_critical: bool,
}

/// Of the board PRO B850M-A WIFI PZ, as MSI Center lists them.
pub const HEADERS: [Header; 5] = [
    header("CPU Fan 1", 1, 20, true),
    header("PUMP SYS Fan 1", 2, 50, true),
    header("SYS Fan 1", 4, 20, false),
    header("SYS Fan 2", 5, 20, false),
    header("SYS Fan 3", 6, 20, false),
];

pub const MAX_TEMPERATURE: u8 = 100;
/// Where critical fans have to run at full speed at the latest.
pub const FULL_SPEED_BY: u8 = 95;

const fn header(name: &'static str, id: u8, min_speed: u8, is_critical: bool) -> Header {
    Header {
        name,
        id,
        min_speed,
        is_critical,
    }
}

pub const fn curve(points: [(u8, u8); 4]) -> Curve {
    let [a, b, c, d] = points;
    [point(a), point(b), point(c), point(d)]
}

const fn point((temperature, speed): (u8, u8)) -> Point {
    Point { temperature, speed }
}

pub fn check(curves: &Curves) -> Result<(), String> {
    for (header, curve) in HEADERS.iter().zip(curves) {
        let name = header.name;
        let rises = curve
            .windows(2)
            .all(|p| p[0].temperature < p[1].temperature && p[0].speed <= p[1].speed);
        if !rises {
            return Err(format!(
                "{name}: each point needs a higher temperature than the one before, and no lower speed"
            ));
        }
        let [first, .., last] = curve;
        if last.temperature > MAX_TEMPERATURE || last.speed > 100 {
            return Err(format!("{name}: the last point is too high"));
        }
        if first.speed < header.min_speed {
            let min = header.min_speed;
            return Err(format!("{name}: the speed has to be at least {min}%"));
        }
        if header.is_critical && (last.speed < 100 || last.temperature > FULL_SPEED_BY) {
            return Err(format!(
                "{name} cools the processor, so it has to reach 100% at {FULL_SPEED_BY} °C or earlier"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Those the user has set in MSI Center.
    pub const USERS: Curves = [
        curve([(0, 20), (45, 35), (65, 70), (80, 100)]),
        curve([(60, 59), (70, 70), (80, 80), (92, 100)]),
        curve([(40, 30), (57, 40), (70, 59), (90, 89)]),
        curve([(40, 50), (55, 70), (70, 90), (85, 100)]),
        curve([(40, 30), (60, 41), (70, 59), (90, 100)]),
    ];

    #[test]
    fn refuses_dangerous_curves() {
        assert_eq!(check(&USERS), Ok(()));
        let with = |fan: usize, points| {
            let mut curves = USERS;
            curves[fan] = curve(points);
            check(&curves)
        };
        // Too slow, full speed too late or never, falling, and too high.
        assert!(with(0, [(0, 10), (45, 35), (65, 70), (80, 100)]).is_err());
        assert!(with(1, [(60, 40), (70, 70), (80, 80), (92, 100)]).is_err());
        assert!(with(1, [(60, 59), (70, 70), (80, 80), (96, 100)]).is_err());
        assert!(with(0, [(0, 20), (45, 35), (65, 70), (80, 99)]).is_err());
        assert!(with(2, [(40, 50), (57, 40), (70, 59), (90, 89)]).is_err());
        assert!(with(2, [(57, 30), (57, 40), (70, 59), (90, 89)]).is_err());
        assert!(with(2, [(40, 30), (57, 40), (70, 59), (101, 89)]).is_err());
        assert!(with(2, [(40, 30), (57, 40), (70, 59), (90, 101)]).is_err());
        assert!(with(2, [(40, 0), (57, 40), (70, 59), (90, 89)]).is_err());
    }
}
