fn main() {
    println!("Hello, world!");




    //println!("Check Coin: {}", value_in_cents(Coin::Quarter));
    
    value_in_cents(Coin::Quarter(UsState::Alaska));
    // coin은 Coin::Quarter(UsState::Alaska)가 된다.
    // 각각 갈래에서 매칭되지 않으며, Coin::Quarter(state)까지 도달한다.
    // 이 시점에 state에 대한 바인딩은 UsState::Alaska가 된다.
    // 이 바인딩을 println! 표현식에서 이용하게 된다.
    // 즉, state에 대한 바인딩이 UsState::Alaska 가 된다.
}


// 매치 갈래의 또 다른 유용한 기능은 패턴과 매칭된 값들 중 일부를 바인딩할 수 있다는 것이다.
// 열거형 배리언트로부터 어떤 값들을 추출하는 것이 이런 것들이다.
// 50개 주 쿼터 동전을 모으기를 시도하고 있다고 할 경우,
// 동전 종류에 따라 동전을 분류하는 예제 이다.
#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
}

// 배리언트 Coin::Quarter 값과 매칭되는 패턴에 state라는 이름을 갖는 변수를 추가한다.
// Coin::Quarter가 매치될 때, state 변수는 그 쿼터 주에 대한 값으로 바인딩 된다.
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {:?}!", state);
            25
        }
    }
}


// enum Coin {
//     Penny,
//     Nickel,
//     Dime,
//     Quarter,
// }
//
// fn value_in_cents(coin: Coin) -> u8 {
//     // `match coin` 부분을 보면,
//     // if에서 이용하는 조건식과 유사하지만 큰 차이점이 있다.
//     // if를 이용할 경우에는 boolean값을 이용하지만,
//     // match에서는 어떤 타입이든 이용할 수 있다.
//     //
//     // match 갈래(arm)를 보면, 패턴과 코드 두 부분으로 이루어져 있다.
//     // 첫번째 갈래에는 값 Coin::Penny로 되어있는 패턴이 있다.
//     // 그 뒤에는 패턴과 코드를 구분해주는 `=>` 연산자가 있다.
//     // 각 갈래는 그 다음 갈래 이전에 쉽표가 있어서 구분이 된다.
//     //
//     // match 표현식이 수행될 때, 결과값을 각 갈래의 패턴에 대해 순차적으로 비교한다.
//     // 만일 어떤 패턴이 그 값과 매칭되면, 패턴과 연관된 코드가 수행된다.
//     // 매칭되지 않는다면, 다음 갈래로 수행을 계속한다.
//     //
//     // 각 갈래와 연관된 코드는 표현식이며, 표현식 결과로 생기는 값은 
//     // 전체 match 표현식에 대해 반환되는 값입니다.
//     match coin {
//         Coin::Penny => {
//             println!("Lucky penny!");
//             1
//         }
//         Coin::Nickel => 5,
//         Coin::Dime => 10,
//         Coin::Quarter => 25,
//     }
// 
// }


