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
    let z = 5;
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
}