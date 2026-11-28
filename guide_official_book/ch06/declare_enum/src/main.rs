//enum IpAddrKind {
//    V4,
//    V6
//}
//
//struct IpAddr {
//    kind: IpAddrKind,
//    address: String,
//}


//enum IpAddr {
//   V4(String),
//   V6(String),
//}





fn main() {
    println!("Hello, world!");

//    let _four = IpAddrKind::V4;
//    let _six = IpAddrKind::V6;
//
//
//    let home = IpAddr {
//        kind: IpAddrKind::V4,
//        address: String::from("127.0.0.1"),
//    };
//
//    let loopback = IpAddr {
//        kind: IpAddrKind::V6,
//        address: String::from("::1"),
//    };
    // kind와 address 값을 함께 이용하기 위해 구조체를 이용했다.
    // 배리언트가 연관된 값을 같게 되었다.

    
//    //열거형 배리언트에 데이터를 직접 넣는 방식을 이용하면
//    //열거형을 구조체 일부로 이용하는 방식보다
//    //더 간결하게 동일한 개념을 표현할 수 있다.
//    //IpAddr 열거형에서 새로운 정의는 두개의 V4와 V6 배리언트로 연관된 String 타입을 갖게된다.
//    // IpAddrKind enum, IpAddr struct 정의도 enum varient 4줄로 깔끔하게 선언되었다.
//    // 변수 선언도 구조체에 enum을 넣은 구조보다 더 깔끔하게 한 줄로 선언된다.
//    let home = IpAddr::V4(String::from("127.0.0.1"));
//    let loopback = IpAddr::V6(String::from("::1"));
//    // 열거형 배리언트 이름이 해당 열거형 인스턴스에 대한 생성자 함수처럼 된다.
//    // 즉, IpAddr::V4()는 String을 받아서 IpAddr타입 인스턴스 결과를 만드느 함수이다.
//    // 열거형을 정의한 결과로 이런 생성자 함수가 자동으로 정의된다.

    
    // 구조체 대힌 열거형을 이용할 경우 또다른 장점:
    // 각 배리언트는 다른 타입과 다른 양의 연관된 데이터를 가질 수 있다.
    // V4 주소에 4개의 u8 값을 저장하길 원하지만, 
    // V6 주소는 하나의 String값으로 표현되길 원할 경우,
    // 구조체로는 이렇게 할 수 없다.
    enum IpAddr {
        V4(u8, u8, u8, u8),
        V6(String),
    }

    let home = IpAddr::V4(127, 0, 0, 1);

    let loopback = IpAddr::V6(String::from("::1"));


    
    enum Message {
        Quit, //연관된 데이터가 전혀 없다.
        Move { x: i32, y: i32 },// 구조체처럼 이름이 있는 필드를 갖는다.
        Write(String),//String을 하나 갖는다.
        ChangeColor(i32, i32, i32),//i32 세개를 갖는다.
    }

    impl Message {
        fn call(&self) {
            //메서드 본문이 여기에 정의된다.
            println!("Message::call()!");
        }
    }

    let m = Message::Write(String::from("hello"));
    m.call();


    let some_number = Some(5);//some_number 타입은 Option<i32>입니다.
    let some_char = Some('e');//some_char타입은 Option<char>이고 서로 다른 타입이다.

    let absent_number: Option<i32> = None;//None 값만 봐서는 동반되는 Some 배리언트가 어떤 타입의
                                          //값을 갖는지 컴파일러가 추론할 수 없다.
                                          //그래서 absent_number가 Option<i32> 타입임을 명시했다.


    let x: i8 = 5;
    let y: Option<i8> = Some(5);

    //let sum = x + y;//error발생! Option<i8>과 i8을 어떻게 더해야 하는지 모른다.
    // 둘은 다른 타입이다.
    // 러스트에서 i8과 같은 타입 값을 가질 때, 컴파일러는 항상 유효한 값을 갖고 있는 것을
    // 보장한다.
    // 값을 이용하기 전에 널인지 확인할 필요도 없이 자신있게 이용할 수 있다.
    // 오직 Option<i8>을 이용할 경우에만 값이 있을지 없을지에 대해 걱정할 필요가 있으며,
    // 컴파일러는 값을 이용하기 전에 이런 경우가 처리되었는지 확인해줄 것이다.
    
//     1. 일반적인 언어(C/C++, Java 등)의 문제점
// 보통 언어에서는 포인터나 참조 타입에 언제든 NULL이 들어갈 수 있습니다.
// 
// 개발자가 "당연히 값이 있겠지" 하고 ptr->value나 x + y처럼 사용하다가, 런타임에 실제로 NULL이 들어오면 Segmentation Fault나 NullPointerException이 터지며 프로그램이 죽습니다.
// 
// 즉, NULL인지 아닌지 매번 확인하는 것은 순전히 개발자의 기억력과 주의력에만 의존합니다.
// 
// 2. 러스트의 해결 방식: 타입 레벨에서의 격리
// 러스트는 이 문제를 해결하기 위해 타입을 아예 둘로 쪼갰습니다.
// 
// 일반 타입 (i8, String 등):
// 
// "여기는 무조건 유효한 값이 들어있다"는 것을 컴파일러가 100% 보장합니다.
// 
// null이라는 개념 자체가 존재하지 않으므로, 널 체크(if x != null)를 할 필요도 없고 그냥 바로 믿고 계산하면 됩니다.
// 
// Option<T> 타입 (Option<i8> 등):
// 
// "값이 있을 수도(Some(값)), 없을 수도(None)" 있는 포장 상자(Enum)입니다.
// 
// 상자 겉면에 "안에 내용물이 없을 수도 있음"이라는 경고 딱지가 붙어 있는 것과 같습니다.
// 
// 3. 왜 Option<i8> + i8이 에러가 날까?
// Rust
// let x: i8 = 5;
// let y: Option<i8> = Some(5);
// let sum = x + y; // 컴파일 에러!
// x는 그냥 알맹이 숫자 5입니다.
// 
// y는 숫자 5가 들어있을 수도 있고 비어있을 수도 있는 '상자'입니다.
// 
// 숫자와 상자를 그냥 더할 수는 없습니다. 만약 러스트가 이걸 그냥 허용해버리면, y에 None(빈 상자)이 들어왔을 때 프로그램이 어떻게 동작해야 할지 알 수 없기 때문입니다.
// 
// 4. "T로 변환해야 한다"의 의미
// 상자 안에 든 값을 꺼내서 진짜 i8로 만들려면, 빈 상자(None)일 때 어떻게 할 것인지 개발자가 코드에 명시해야만 컴파일을 통과시켜 줍니다.
// 
// 기본값 지정해서 꺼내기 (unwrap_or):

//  ~~~Rust
//  // y가 Some이면 안의 값을 꺼내고, None이면 0을 씀
//  let sum = x + y.unwrap_or(0);
//  패턴 매칭으로 분기 처리 (match):
//  ~~~
//  
//  ~~~Rust
//  let sum = match y {
//      Some(val) => x + val, // 값이 있을 때
//      None => x,            // 비어 있을 때
//  };
//  ~~~
//  이처럼 "값이 없을 가능성이 있는 데이터는 애초에 상자에 담아두고, 상자를 까는 시점에 예외 처리를 강제함으로써 런타임 버그를 컴파일 타임에 원천 차단한다"는 것이 해당 설명의 요지입니다.
//  


}
