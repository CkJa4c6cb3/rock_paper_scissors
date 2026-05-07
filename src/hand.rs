pub enum Hand {
    Rock,
    Scissors,
    Paper,
}

pub fn parse_hand(input: u32) -> Option<Hand> {
    match input {
        1 => Some(Hand::Rock),
        2 => Some(Hand::Scissors),
        3 => Some(Hand::Paper),
        _ => None,
    }
}
