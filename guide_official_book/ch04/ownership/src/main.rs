fn main() {
//    println!("Hello, world!");

    //---------------------------------------
    //{
    //                    // s는 아직 선언되지 않아서 여기서는 유효하지 않습니다.
    //    let s = "hello";// 이 지점부터 s가 유효합니다

    //    // s로 어떤 작업을 합니다.
    //                    // 이 스코프가 종료되었고, s가 더 이상 유효하지 않습니다.
    //}


    //---------------------------------------
    //let mut s = String::from("hello");

    //---------------------------------------
    //s.push_str(", world!");

    //println!("{}", s);
    //---------------------------------------
    
    //---------------------------------------
    //{
    //    let s = String::from("hello");//s는 이 지점부터 유효합니다.
    //    // s를 가지고 무언가 합니다.
    //}                               // 이 스코프가 종료되었고, s는 더 이상 
    //                                // 유효하지 않습니다.
    //---------------------------------------

    //let x = 5;
    //let y = x;

    //let s1 = String::from("hello");
    //let s2 = s1;

    //println!("{}, world!", s1);// 유효하지 않은 참조자 이용을 감지한 러스트가 에러를 낸다.



   // let s1 = String::from("hello");
   // let s2 = s1.clone();

   // println!("s1 = {}, s2 = {}", s1, s2);//deep copy이기 때문에 유효하지 않은 참조자 문제가 없다

    //let x = 5;
    //let y = x;
    //println!("x = {}, y = {}", x, y);//Stack 변수이기 때문에 유효하지 않은 참조자 문제가 없다
                                     //그리고 이동하지 않았다는 것을 의미한다.
                                     //러스트에는 정수형처럼 스택에 저장되는 타입에 달아 놓을 수
                                     //있는 Copy트레이트가 있다.
                                     //어떤 타입에 Copy트레이트가 구현되어 있으면,
                                     //이동되지 않고 copy가 된다. 그러므로 대입 연산 뒤에도
                                     //이용할 수 있다.
    // Drop 트레이트가 구현되어있으면, 
    // Copy 트레이트가 구현되지 않는 경우도 있다.


    //let s1 = gives_ownership(); //gives_ownership이 return 값을 s1으로 이동시킵니다.

    //let s2 = String::from("hello"); //s2가 스코프 안으로 들어옵니다.

    //
    //let s3 = takes_and_gives_back(s2);  //s2는 takes_and_gives_back로 이동되는데,
    //                                    //이 함수 또한 return값을 s3으로 이동시킵니다.


    let s1 = String::from("hello");

    let (s2, len) = calculate_length(s1);

    println!("The length of '{}' is {}.", s2, len);

}

fn gives_ownership() -> String {    //gives_ownership은 return값을
                                    //자신의 caller 함수로 이동시킬 것입니다.

    let some_string = String::from("yours"); //some_string이 스코프 안으로 들어옵니다.

    some_string
}

// 이 함수는 String을 취하고 return합니다.
fn takes_and_gives_back(a_string: String) -> String {// a_string이 스코프 안으로 들어옵니다.

    a_string//a_string이 return되고 caller 쪽으로 이동합니다.
}

fn calculate_length(s: String) -> (String, usize) {
    let length = s.len();
    (s, length)
}
