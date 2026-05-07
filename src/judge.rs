use crate::hand::Hand;

pub enum Result {
    Win,
    Lose,
    Draw,
}
//文字列が常に固定だから&'static strになるらしい Stringだと可変長宣言だからNG
pub fn judge(player: &Hand, cpu: &Hand) -> Result {
    let result = match (player, cpu) {
        (Hand::Rock, Hand::Scissors) => Result::Win,
        (Hand::Scissors, Hand::Paper) => Result::Win,
        (Hand::Paper, Hand::Rock) => Result::Win,

        (Hand::Rock, Hand::Paper) => Result::Lose,
        (Hand::Scissors, Hand::Rock) => Result::Lose,
        (Hand::Paper, Hand::Scissors) => Result::Lose,

        _ => Result::Draw,
    };
    result
}
