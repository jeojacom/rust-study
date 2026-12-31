fn main() {
    // String::from()
    // String type의 연관 함수. 힙(Heap)에 필요한 만큼 메모리를 요청(할당)
    // 데이터(글자 내용)은 힙에, s자체(힙의 포인터)는 스택에 저장됨
    // 힙(Heap)영역의 소유자는 변수 s가 됨
    let s = String::from("Hello");

    // 이동(move) : 문자열의 소유자가 s에서 t로 바뀜. 힙의 글자 내용은 복사되지 않고 그대로 있음
    let mut t = s;
    // println!("{}", s); // Error: 소유권이 t로 이동해서 s는 더 이상 사용 불가

    // 데이터가 힙에 있기에 크기를 늘릴수 있음 (용량이 모자라면 메모리를 재할당)
    t.push_str(", world!");
    println!("{}", t); // t 사용 끝

    // ------------------------------------------------------------ //
    // s2에 s1을 복사하는 경우
    // s1에는 포인터,길이,용량 세 가지 정보가 있음
    // 포인터는 데이터 Hello가 들어있는 Heap영역의 시작주소를 가리킴
    let s1 = String::from("Hello");
    // s2에 s1을 대입하면 s1의 포인터,길이,용량을 복사함. Heap의 데이터는 복사하지 않음!
    let s2 = s1;
    // s1은 더이상 유효하지 않음(사용 불가)이므로 에러
    //println!("s1: {}", s1); // Error. s1 value borrowed here after move
    println!("s2: {}", s2);

    // clone()을 사용하면 힙영역에 데이터를 복사함 (Hello 라는 데이터가 두개가 됨)
    let s3 = s2.clone();
    println!("s2: {}, s3: {}", s2, s3);

    // ------------------------------------------------------------ //
    // Copy 트레이트가 있는 타입은 대입하면 이동하지 않고 복사(Copy)됨. 그래서 x도 계속 사용 가능
    // 스칼라 타입(정수형, 실수형, bool, char)과, Copy 가능한 타입으로만 구성된 튜플(예: (i32, i32))이 해당됨
    // 직접 만든 struct는 스택에만 있어도 기본은 이동. #[derive(Clone, Copy)]를 붙여야 복사됨
    let x = 5;
    let y = x;
    println!("x: {}, y: {}", x, y); // 정상 출력

    // ------------------------------------------------------------ //
    // 소유권과 함수
    takes_ownership(s2);
    // println!("s2: {}", s2); // Error: s2의 소유권이 takes_ownership으로 이동해서 사용 불가.
    
    makes_copy(x);
    println!("x: {}", x); // 정상 출력

    // ------------------------------------------------------------ //
    // 반환 값과 스코프
    // 소유권은 값을 반환하는 과정에서도 이동함
    let s4 = gives_ownership(s3);
    // println!("s3: {}", s3); // Error: s3의 소유권은 함수를 거쳐 s4로 이동함. s3은 사용 불가
    println!("s4: {}", s4); // 정상 출력 데이터는 해제되지 않고 s4가 갖고 있음

    // ------------------------------------------------------------ //
    // 참조와 대여
    // 1. 불변 참조자
    // 값의 소유권 대신 개체의 참조(데이터의 주소)를 함수에 넘김
    let mut s5 = String::from("Hello");
    let len = calculate_length(&s5); // s5의 소유권은 calculate_length 함수로 이동하지 않음
    println!("length of s5 is {}", len); // 정상 출력

    // change 함수는 컴파일 불가. some_string은 불변 참조이므로 변경 불가
    // change(&s5); 

    // 2. 가변 참조자 
    // change_change 함수는 컴파일 가능. some_string은 가변 참조이므로 변경 가능
    change_change(&mut s5); // s5의 가변 참조자를 생성
    println!("s5: {}", s5); // "s5: Hello, world"

    // (주의!) 어떤 값에 대한 가변 참조자가 있다면, 그 값에 대한 참조자는 더 이상 만들 수 없다는 제약이 있음
    // Rust는 데이터 경합을 방지해 줌
    // let r1 = &mut s5;
    // let r2 = &mut s5; // Error: second mutable borrow occurs here
    // println!("r1: {}, r2: {}", r1, r2); 

    // 3. 어떤 값(s5)의 불변 참조가 있는 한 가변 참조자를 만들 수 없음
    let r1 = &s5; // 문제없음
    let r2 = &s5; // 문제없음
    // let r3 = &mut s5; // Error: cannot borrow `s5` as mutable because it is also borrowed as immutable
    println!("{} and {}", r1, r2); // Hello, world and Hello, world

    // 컴파일러가 봤을때 r1,r2는 위 println 이후로 사용되지 않음
    // 따라서 s5의 불변 참조자는 이후로 없다고 판단 "가변 참조자"를 만들 수 있게 됨
    let r3 = &mut s5;
    println!("r3: {}", r3); // Hello, world

    // 4. 댕글링 참조(Dangling pointer)
    // 댕글링 참조는 이미 해제된 메모리를 가리키는 포인터를 말함. Rust는 컴파일 단계에서 막아줌

    // dangle 함수는 댕글링 참조를 반환하므로 컴파일 불가
    // let reference = dangle();

    // dangle_dangle 함수는 String을 소유권과 함께 반환 하므로 문제 없음
    // reference은 String의 소유권을 가지고 있으므로 s가 mutable이 아니더라도 mut 설정이 가능
    let mut reference = dangle_dangle();
    reference.push_str(", world"); // String을 소유한 mut 변수이므로 변경 가능
    println!("reference: {}", reference); // reference: hello, world
    
    // ------------------------------------------------------------ //
    // 슬라이스
    // 슬라이스는 컬렉션을 통째로 참조하는것이 아닌 연속된 일련의 요소를 참조하게 함
    // (중요!) 참조자의 일종으로써 "소유권"을 갖지 않음 !

    // 슬라이스의 이해
    // reference : 포인터는 인덱스 0, 길이 12, 용량 12 (String은 용량이 있음)
    // hello : 포인터는 인덱스 0, 길이 5 (슬라이스는 포인터와 길이만 있음)
    // comma : 포인터는 인덱스 5, 길이 1
    // world : 포인터는 인덱스 7, 길이 5
    // 0 1 2 3 4 5 6 7 8 9 10 11
    // h e l l o ,   w o r l  d
    let hello = &reference[0..5]; // hello는 reference의 소유권을 가지지 않음
    let comma = &reference[5..6];
    let world = &reference[7..12];
    println!("{}{}{}", hello, comma, world); // hello,world


    // Bad Example
    // 어떤 문장의 첫 단어를 출력하고 싶다고 가정
    let word_index = first_word_bad(&reference); // hello, world의 첫번쨰 공백 위치 6을 반환
    println!("word_index: {}", word_index); // word_index: 6
    println!("{}", &reference[0..word_index]); // hello, 가 출력됨
    // 나쁜 이유: word_index는 그냥 숫자라 reference와 연결이 없음
    // 이 사이에 reference.clear()를 해도 컴파일은 되고, 실행 중에 프로그램이 죽음(panic)


    // Good Example
    // first_word_bad 함수를 first_word_good로 수정, 첫 단어를 반환하게

    // 1. &str 타입을 빌려서 넣는 경우
    // &str: 다른 곳에 있는 문자열을 빌려서 읽는 타입. 주소와 길이만 저장함
    // 데이터의 소유자가 아니므로 push_str 등으로 변경 불가
    // 데이터의 위치: String을 빌렸으면 힙, "Hello" 같은 리터럴이면 실행 파일 안
    let new_reference: &str = "good bye"; 
    let word = first_word_good(new_reference); // first_word_bad와 다르게 String Type이 아니어도 됨
    // new_reference.clear(); // Error: &str은 소유자가 아니라서 clear() 메소드가 없음
    println!("first_word_good: {}", word); // first_word_good: good

    // 2. String을 빌려서 넣는 경우
    let word = first_word_good(&reference);
    // reference.clear(); // Error: word가 reference를 빌려 보는 중이고, 아래 println에서 word를 또 쓰기 때문
    println!("first_word_good: {}", word); // first_word_good: hello,


    // 다른 언어라면 여기서 t,s4,s5,reference등의 메모리를 해제 해줘야함 (e.g free(t); )
} // 러스트에서는 변수가 범위(Scope)를 벗어나면 자동으로 drop이라는 함수를 호출 메모리를 해제함 즉 이 중괄호에서 힙 영역 모든 변수는 해제됨
// s, s1, s2, s3는 아무것도 가지고 있지 않아서 해제 할게 없음



fn takes_ownership(s: String) {
    println!("{}", s);
} // drop: 힙에 데이터를 갖는 변수가 스코프를 벗어나면 해당 데이터가 이동하여 소유권이 다른 변수에 이동되지 않은 이상 사라짐
// 소유권을 넘겨받은 s가 스코프를 벗어나서 해제됨

fn makes_copy(i: i32) {
    println!("{}", i);
}

fn gives_ownership(s: String) -> String {
    s
}

// borrow: &String처럼 데이터의 주소를 넘겨주는 것. 데이터의 소유권은 변하지 않음
fn calculate_length(s: &String) -> usize {
    s.len()
}

// fn change(some_string: &String) {
    // some_string.push_str(", world");
//}

fn change_change(some_string: &mut String) {
    some_string.push_str(", world");
}

// fn dangle() -> &String { // Error: s는 스코프를 벗어나면 해제되므로 댕글링 참조가 됨
//     let s = String::from("hello");
//     &s
// }

fn dangle_dangle() -> String {
    let s = String::from("hello");
    s
}

fn first_word_bad(s: &String) -> usize {
    let bytes = s.as_bytes(); // as_bytes 메소드로 문자열을 바이트 배열로 변환

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }

    s.len()
}

fn first_word_good(s: &str) -> &str {
    let bytes = s.as_bytes(); // as_bytes 메소드로 문자열을 바이트 배열로 변환

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' { // 공백 문자를 만나면
            return &s[0..i]; // 공백 문자 이전의 문자열을 반환
        }
    }

    &s[..] // 공백 문자가 없으면 전체 문자열을 반환
}
