//! Fan curves, and which of them are safe.

use serde::{Deserialize, Serialize};

use super::board::Header;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    /// Of the processor, in degrees Celsius.
    pub temperature: u8,
    /// Percent.
    pub speed: u8,
}

/// Between the points the speed changes evenly.
pub type Curve = [Point; 4];
/// One for each header of the board.
pub type Curves = Vec<Curve>;

const MAX_FANS: usize = 8;
pub const MAX_TEMPERATURE: u8 = 100;
/// Where critical fans have to run at full speed at the latest.
pub const FULL_SPEED_BY: u8 = 95;

pub const fn curve(points: [(u8, u8); 4]) -> Curve {
    let [a, b, c, d] = points;
    [point(a), point(b), point(c), point(d)]
}

const fn point((temperature, speed): (u8, u8)) -> Point {
    Point { temperature, speed }
}

/// Whether these can be curves of any board.
pub fn check_shape(curves: &[Curve]) -> Result<(), String> {
    let is_valid = (1..=MAX_FANS).contains(&curves.len())
        && curves.iter().all(|curve| {
            curve
                .windows(2)
                .all(|p| p[0].temperature < p[1].temperature && p[0].speed <= p[1].speed)
                && curve[3].temperature <= MAX_TEMPERATURE
                && curve[3].speed <= 100
        });
    if is_valid {
        Ok(())
    } else {
        Err("The fan curves are not valid".into())
    }
}

/// Whether they are safe for the fans of this board.
pub fn check(headers: &[Header], curves: &[Curve]) -> Result<(), String> {
    if headers.len() != curves.len() {
        return Err("This fan profile was made for another motherboard".into());
    }
    for (header, curve) in headers.iter().zip(curves) {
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
        if header.is_critical() && (last.speed < 100 || last.temperature > FULL_SPEED_BY) {
            return Err(format!(
                "{name} cools the processor, so it has to reach 100% at {FULL_SPEED_BY} °C or earlier"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
pub mod tests {
    use super::{super::board::MSI_B850M, *};

    /// Those the user has set in MSI Center.
    pub const USERS: [Curve; 5] = [
        curve([(0, 20), (45, 35), (65, 70), (80, 100)]),
        curve([(60, 59), (70, 70), (80, 80), (92, 100)]),
        curve([(40, 30), (57, 40), (70, 59), (90, 89)]),
        curve([(40, 50), (55, 70), (70, 90), (85, 100)]),
        curve([(40, 30), (60, 41), (70, 59), (90, 100)]),
    ];

    #[test]
    fn refuses_dangerous_curves() {
        assert_eq!(check(MSI_B850M.headers, &USERS), Ok(()));
        let with = |fan: usize, points| {
            let mut curves = USERS;
            curves[fan] = curve(points);
            check(MSI_B850M.headers, &curves)
        };
        assert!(check(MSI_B850M.headers, &USERS[..3]).is_err());
        assert_eq!(check_shape(&USERS[..3]), Ok(()));
        assert!(check_shape(&[]).is_err());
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
