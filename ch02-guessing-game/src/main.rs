use std::io;
use std::cmp::Ordering;
use rand::Rng;

// Rust의 실행 파일은 항상 main에서 시작
fn main() {

    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
        // 기본 출력
        println!("Please input your guess.");

        // 변수 선언
        // mutable 변경 가능한 변수, Rust에선 기본 unmutable 변수
        // String::new()는 연관 함수 String 타입의 새 빈 문자열을 생성 (ts의 static)
        let mut guess = String::new();

        // 입력 한 줄을 읽어서 guess에 써 넣음
        // &mut = 고쳐도 되게 빌려줌
        io::stdin()
            .read_line(&mut guess) 
            .expect("Failed to read line"); // 실패하면 메시지 띄우고 프로그램 종료

        // 셰도잉 변수, 셰도잉 변수는 중복 선언 가능
        // guess를 String 타입에서 u32 타입으로 변환
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num, // 숫자가 맞으면 숫자 반환
            Err(_) => continue, // 숫자가 아니면 loop 처음으로
        };

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal =>  { 
                println!("You win!");
                break;
            },
        }
    }
}
