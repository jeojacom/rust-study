fn main() {
    // ** 변수 ** // 
    let x = 5;
    println!("The value of x is: {x}");
    // x = 6; // Error: 기본 변수는 immutable 이기에 변경 불가 

    let mut y = 10; // mutable 변수
    println!("The value of y is: {y}");
    y = 5; // mutable 변수는 변경 가능
    println!("The value of y is: {y}");

    // ------------------------------------------------------------ //
    // ** 상수 ** //
    // 상수는 값의 타입을 반드시 명시 해야함
    // 전역 스코프 포함 어디서든 선언 가능
    // 컴파일할 때 값이 정해져야 함 (실행 중에 계산한 값은 못 넣음)
    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    println!("The value of THREE_HOURS_IN_SECONDS is: {THREE_HOURS_IN_SECONDS}");

    // ------------------------------------------------------------ //
    // ** 섀도잉 ** //
    let z: i64 = 5;
    println!("The value of z is: {z}"); // 5

    // 섀도잉 : let으로 새롭게 변수를 할당
    // 새롭게 할당하기에 전혀다른 type도 지정 가능
    let z = 6;
    {
        // 새로운 변수 선언
        let z = z * 2;
        println!("The value of z in the inner scope is: {z}"); // 12
    }
    // 스코프를 벗어난 순간 원래의 변수 값으로 복귀
    println!("The value of z in the outer scope is: {z}"); // 6

    // 섀도잉 : 새롭게 변수 할당하기에 다른 type도 지정 가능
    let z = "six";
    println!("The value of z is: {z}"); // six

    // ------------------------------------------------------------ //
    // ** 데이터 타입 ** //
    // 러스트는 정적 타입 언어로, 변수 타입이 컴파일 시점에 정해져 있어야함
    // 가능한 경우 컴파일러가 타입 추론을 해주지만, 명시적으로 지정이 필요한 경우 에러 발생
    
    // 1. 스칼라 타입 (Scalar Types)
    // 1-1. 정수 타입 (Integer Types) 8~128 비트
    const SIGNED_INT:i8 = -10; // 부호 있음 8비트 정수
    const UNSIGNED_INT:u32 = 150; // 부호 없음 32비트 (※ 정수 기본타입은 32비트)
    const ARCH_SIGNED_INT:isize = -20; // 프로그램 동작 환경(32/64비트)에 따라 크기 결정
    const ARCH_UNSIGNED_INT:usize = 20; // 프로그램 동작 환경(32/64비트)에 따라 크기 결정
    println!("The value of SIGNED_INT is: {SIGNED_INT}, the value of UNSIGNED_INT is: {UNSIGNED_INT}, the value of ARCH_SIGNED_INT is: {ARCH_SIGNED_INT}, the value of ARCH_UNSIGNED_INT is: {ARCH_UNSIGNED_INT}");

    // 1-2. 부동소수점 타입
    const FLOAT:f32 = 3.14; // 32비트 부동소수점
    const DOUBLE:f64 = 3.14159265358979323846; // 64비트 부동소수점
    let area_a = (UNSIGNED_INT * UNSIGNED_INT) as f32 * FLOAT;
    let area_b = (UNSIGNED_INT * UNSIGNED_INT) as f64 * DOUBLE;
    println!("Circle area: {area_a} = {UNSIGNED_INT} * {UNSIGNED_INT} * {FLOAT}\nCircle area: {area_b} = {UNSIGNED_INT} * {UNSIGNED_INT} * {DOUBLE}");
    
    // 1-3. 불리언 타입
    let t = true; // 타입 추론
    let f:bool = false;
    println!("The value of t is: {t}, the value of f is: {f}");

    // 1-4. 문자 타입
    let c:char = 'Z';
    let str: &str = "Hello, world!";
    println!("The value of c is: {c}, the value of str is: {str}");
    // ------------------------------------------------------------ //
    // 2. 복합 타입 (Compound Types)
    // 2-1. 튜플 타입
    let ip_address: (&str, u8) = ("127.0.0.1", 32); // 튜플 타입
    let (ip, subnet) = ip_address;
    let ip_addr= ip_address.0;
    let subnet_mask = ip_address.1;
    println!("{}/{}", ip_address.0, ip_address.1); // 127.0.0.1/32
    println!("{ip_addr}/{subnet_mask}");
    // println!("{ip_address.0}/{ip_address.1}"); //  Error: {} 안에는 변수 이름만 가능 (.0 접근 불가)
    println!("{ip}/{subnet}");

    // 2-2. 배열 타입
    let months:[&str; 12]  = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    let numbers:[i32; 5] = [1, 2, 3, 4, 5];
    let fives = [3; 5];

    let my_birth_month: &str = months[7];
    let my_wife_birth_month: &str = months[10];
    // const my_wife_birth_month: &str = months[10]; // Error: month배열이 let이기에 const로 선언 불가
    println!("My birth month is: {my_birth_month}, my wife's birth month is: {my_wife_birth_month}");
    println!("{}",numbers[3]);
    println!("{}",fives[4]);

    // println!("{}",months[12]); // Error: 배열 인덱스 초과

    // ------------------------------------------------------------ //
    // ** 함수 ** //
    // 함수는 main 위에 있어도 아래 있어도 상관없음
    print_one();

    // Rust는 표현식 기반의 언어 (let이나 함수 정의 정도만 구문)
    // 표현식은 값이 나오는 코드, 구문은 일만 하고 값은 나오지 않는 코드
    // 구분법: let x = 뒤에 넣을 수 있으면 표현식
    // 표현식 끝에 세미콜론을 붙이면 값을 버리고 구문이 됨
    let some_number:i32 = 77; // 구문
    println!("The value of some_number + 1 is: {}", some_number + 1); // some_number + 1는 표현식
    println!("The value of plus(1, 2) is: {}", plus(1, 2)); // plus(1,2)는 표현식
    // let x = (let y = 6); // x에 넣을수 있는 값이 없어서 에러 다른 언어처럼 x = y = 6 과 같이 쓸수 없음

    // 중괄호 블록도 표현식. 세미콜론 없는 마지막 줄이 블록의 값이 됨
    let block_value = {
        let a = 3;
        a + 1
    };
    println!("The value of block_value is: {block_value}");

    // ------------------------------------------------------------ //
    // ** 제어 표현식 ** //
    // if도 표현식이라서 결과를 바로 변수에 넣을 수 있음
    let score = 91;
    let grade = if score >= 90 { "A" } else { "B" }; // A
    println!("The grade is: {grade}");
    // 반면 TypeScript의 if는 구문이라 값이 없어서, 변수를 먼저 만들어두고 채워야 함
    // (한 줄로 쓰려면 if 대신 삼항 연산자를 써야 함)
    // let grade: string;
    // if (score >= 90) { grade = "A"; } else { grade = "B"; }

    // 조건식은 반드시 bool이어야 함. TS처럼 아래와 같이 쓸수 없음
    // if score { // Error: score는 i32이라 bool이 아니라서 에러
    //     println!("Score is greater than 0");
    // }

    // 타입 호환이 안되는 경우 에러
    // let high_grade = if score >= 95 { 1000 } else { "one thousand" }; // Error: 타입 호환이 안되는 경우 에러

    // ------------------------------------------------------------ //
    // ** 반복문 ** //
    // 1. loop : 무한 반복. 루프 안에서 탈출 조건을 직접 써야함
    let mut counter = 0;
    loop {
        counter += 1;
        println!("Counter: {counter}");
        if counter == 5 {
            break; // 없으면 무한 반복
        }
    }

    // 1-1. 중첩 루프
    counter = 0;
    'this_point: loop {
        println!("Counter First Loop = {counter}");
        let mut remaining = 5;

        loop {
            println!("remaining = {remaining}");
            if remaining == 4 {
                break; // 해당 지점의 가장 가까운 루프 탈출 (println!("remain.. 위)
            }
            if counter == 1 {
                break 'this_point; // 포인트로 지정한 루프 탈출
            }
            remaining -= 1;
        }
        counter += 1;
    }
    // Counter First Loo = 0
    // remaining = 5
    // remaining = 4
    // Counter First Loo = 1
    // remaining = 5

    // 2. while : 조건식이 true인 동안 반복
    // 2-1. while문
    let eol = 5;
    let mut machine_age = 0;
    while machine_age != eol {
        println!("Machine is running"); // 3회 출력
        machine_age += 1;
        if machine_age == 3 {
            println!("Machine is stopping"); // 1회 출력
            break;
        }
    }

    // 2-2. while문 + 배열
    let numbers = [1, 2, 3, 4, 5];
    let mut index = 0;
    while index < 5 {
        println!("number = {}", numbers[index]);
        index += 1;
        if index == 2 { break };
    }
    // number = 1
    // number = 2

    // 3. for 문
    // 3-1. for 배열
    // 아래와 같이 for문은 index를 자동으로 계산할수 있어서 가장 많이 쓰임
    for element in numbers {
        println!("for loop number = {}", element);
    }
    // for loop number = 1
    // for loop number = 2
    // for loop number = 3
    // for loop number = 4
    // for loop number = 5

    // 3-2. for 범위 지정
    // rev()는 범위 값을 역순으로 만들어줌
    // 1..3은 1부터 2까지 (1,2) 출력
    // 1..=4은 1부터 4까지 (1,2,3,4) 출력
    for el in (1..3).rev() {
        println!("for range loop = {}", el);
    }
    // for el loop = 2
    // for el loop = 1

}

fn print_one() {
    println!("1");
}

fn plus(x: i32, y: i32) -> i32 {
    // 세미콜론이 없으면 표현식이 됨. 이 함수는 x + y를 return함
    // 세미콜론을 붙이면 (x + y;) 구문이 되어 값을 버리게됨. i32 return값이 없어서 에러가 됨
    x + y
}
