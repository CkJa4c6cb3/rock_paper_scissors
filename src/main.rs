//モジュールの読み込み宣言
mod hand;
mod judge;

//モジュール内のどれを使うかの宣言
use hand::parse_hand;
use judge::{Result, judge};

use rand::Rng;
use std::io;

fn main() {
    let mut user_input = String::new();
    println!("グー(1)、パー(2)、チョキ(3)のどれかを入力してください");
    io::stdin().read_line(&mut user_input).expect("入力失敗");

    let hand_number: u32 = user_input.trim().parse().expect("数字を入れて");
    let player = parse_hand(hand_number).unwrap();

    //これで1,2,3になる(1..3)だと1以上3未満だから1,2しか出ない
    let random = rand::thread_rng().gen_range(1..=3);
    let cpu = parse_hand(random).unwrap();

    let result = judge(&player, &cpu);

    match result {
        Result::Win => println!("勝ち!"),
        Result::Lose => println!("負け!"),
        Result::Draw => println!("あいこ!"),
    }

    println!("相手の手：{}", random);
}
