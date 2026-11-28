#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    //println!("Hello, world!");

    let width1 = 30;
    let height1 = 50;

    //area 함수는 두개의 매개 변수를 갖고 있는데, 
    //두 변수가 서로 연관되어 있다는 걸 명시적으로 표현하면 더 좋다.
//    println!(
//        "The area of the rectangle is {} square pixels.", 
//        area(width1, height1));

    //튜플로 리팩터링
    // 매개변수도 하나만 넘기면 되고, 더 좋은 코드가 됬다.
    // 그렇지만, 프로그램을 구현할 경우,
    // 0번이 width이고 1번이 height인 것을 기억하고 있어야 한다.
//    let rect1 = (30, 50);
//    println!(
//        "The area of the rectangle is {} square pixels.",
//        area(rect1)
//    );

    //구조체로 리팩터링
    // area 함수 매개변수는 rectangle 하나로도 충분하다.
    // main함수에서 area()함수 호출 이후에 rect1을 더 이용할 수 없으므로,
    // rectangle 매개변수 타입을 불변참조자 타입으로 정하여 소유권을 가져오도록 만들었다.
    // 불변 참조자 타입이므로 함수 시그니처와 호출 부분에 &를 붙인다.
    // 
    // area()함수 시그너처는 의미(Rectangle width, height를 이용한 넓이 계산)를 명확히 알려줄 수 있으며
    // width, height가 서로 연관된 값인 것도 알 수 있고,
    // 0, 1 대신 서술적인 필드명을 제공한다. 더 명료해졌다.
    //let rect1 = Rectangle {
    //    width: 30,
    //    height: 50,
    //};

    //println!(
    //    "The area of the rectangle is {} square pixels.",
    //    area(&rect1)
    //);
    //

    let scale = 2;
    let rect1 = Rectangle {
        width: dbg!(scale * 30),
        height: 50,
    };

    println!("rect1 is {:?}", rect1);
    println!("rect1 is {:#?}", rect1);
    dbg!(&rect1);
}

//fn area(width: u32, height: u32) -> u32 {
//    width * height
//

//fn area(dimension: (u32, u32)) -> u32 {
//    dimension.0 * dimension.1
//}


fn area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}

