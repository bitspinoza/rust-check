fn main() {
    //println!("Hello, world!");
    
    let s = String::from("hello world");

    let hello = &s[0..5];
    let world = &s[6..11];

    println!("{}, {}", hello, world);

    let s = String::from("hello");
    let slice = &s[0..2];
    println!("slice {}, {}", slice, line!());
    let slice = &s[..2];
    println!("slice {}, {}", slice, line!());


    let s = String::from("hello");
    let len = s.len();
    let slice = &s[3..len];
    println!("slice {}, {}", slice, line!());
    let slice = &s[3..];
    println!("slice {}, {}", slice, line!());

    let s = String::from("hello");
    let len = s.len();
    let slice = &s[0..len];
    println!("slice {}, {}", slice, line!());
    let slice = &s[..];
    println!("slice {}, {}", slice, line!());

    
    let my_string = String::from("hello world");

    let word = first_word(&my_string[0..6]);
    println!("word {}, {}", slice, line!());
    let word = first_word(&my_string[..]);
    println!("word {}, {}", slice, line!());

    let word = first_word(&my_string);
    println!("word {}, {}", slice, line!());

    let my_string_literal = "hello world";

    // `first_word`는 문자열 리터럴 일부 혹은 전체 슬라이스에 대해 작동한다.
    let word = first_word(&my_string_literal[0..6]);
    println!("word {}, {}", slice, line!());
    let word = first_word(&my_string_literal[..]);
    println!("word {}, {}", slice, line!());

    let word = first_word(my_string_literal);
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

