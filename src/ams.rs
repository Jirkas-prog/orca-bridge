//! Virtual positions only. No printer selection, log, inventory or material lookup.
use crate::{job::Problem, settings::MAX_SLOTS};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    Ams(u8),
    External,
}
impl Slot {
    pub fn label(self) -> String {
        match self {
            Self::External => "Ext".into(),
            Self::Ams(n) => format!("{}{}", char::from(b'A' + n / 4), n % 4 + 1),
        }
    }
}

// V0 omits external assignments (-1). Orca's mapping_info includes the
// unmodified external id 255 (254 on a second extruder). Never map -1 to A1.
pub fn mapping(use_ams: bool, values: &[i32]) -> Result<Vec<Slot>, Problem> {
    if values.len() > 64 {
        return Err(Problem::Slot);
    }
    if !use_ams {
        return Ok(vec![Slot::External]);
    }
    values
        .iter()
        .copied()
        .filter(|n| *n != -1)
        .map(|id| match id {
            254 | 255 => Ok(Slot::External),
            n if (0..i32::from(MAX_SLOTS)).contains(&n) => Ok(Slot::Ams(n as u8)),
            _ => Err(Problem::Slot),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_mapping() {
        assert_eq!(mapping(false, &[-1]), Ok(vec![Slot::External]));
        assert_eq!(mapping(true, &[-1, 1, -1]), Ok(vec![Slot::Ams(1)]));
        assert_eq!(mapping(true, &[-1]), Ok(vec![]));
        assert_eq!(mapping(true, &[16]), Err(Problem::Slot));
        assert_eq!(mapping(true, &[-2]), Err(Problem::Slot));
        assert_eq!(mapping(true, &[0; 65]), Err(Problem::Slot));
        assert_eq!(
            mapping(true, &[0, 4, 9, 15, 255])
                .unwrap()
                .into_iter()
                .map(Slot::label)
                .collect::<Vec<_>>(),
            ["A1", "B1", "C2", "D4", "Ext"]
        );
    }
}
