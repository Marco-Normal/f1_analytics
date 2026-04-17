use crate::db::SCRaceCategory;

/// Result of the safety-car probability analysis.
#[derive(Debug)]
pub struct SCProbability {
    /// Total races in the database
    pub total_races: i64,
    /// Races with zero safety cars
    pub zero_sc: i64,
    /// Races with at least one safety car
    pub at_least_one: i64,
    /// Races with two or more safety cars
    pub two_or_more: i64,
    /// P(≥2 SC | ≥1 SC) — given a race had a SC, probability it had another
    pub probability_of_another: f64,
}

pub fn calculate_conditional_probability(categories: Vec<SCRaceCategory>) -> SCProbability {
    let zero = categories
        .iter()
        .find(|c| c.category == "0")
        .map(|c| c.count)
        .unwrap_or(0);

    let one = categories
        .iter()
        .find(|c| c.category == "1")
        .map(|c| c.count)
        .unwrap_or(0);

    let two = categories
        .iter()
        .find(|c| c.category == "2")
        .map(|c| c.count)
        .unwrap_or(0);

    let three_plus = categories
        .iter()
        .find(|c| c.category == "3+")
        .map(|c| c.count)
        .unwrap_or(0);

    let total_races = zero + one + two + three_plus;
    let at_least_one = one + two + three_plus;
    let two_or_more = two + three_plus;

    let probability_of_another = if at_least_one > 0 {
        two_or_more as f64 / at_least_one as f64
    } else {
        0.0
    };

    SCProbability {
        total_races,
        zero_sc: zero,
        at_least_one,
        two_or_more,
        probability_of_another,
    }
}
