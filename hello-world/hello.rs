fn main() {
    println!("Hello world!");
    let x = 5 + 5;
    println!("X={}", x);
    println!("X={:b}", x); // binary
    println!("X={:o}", x); // octal
    println!("X={:x}", x); // hex

    println!("{0}, this is {1}. {1} this is {0}", "BOB", "Dawid");
    println!("{subject} {verb} {object}", object="the lazy dog", verb="jumps over", subject="the quick brown fox");

    // You can right-justify text with a specified width. This will
    // output "    1". (Four white spaces and a "1", for a total width of 5.)
    println!("{number:>5}", number=1);

    // You can pad numbers with extra zeroes,
    println!("{number:0>5}", number=10); // 00010
    // and left-adjust by flipping the sign. This will output "10000".
    println!("{number:0<5}", number=1); // 10000

    // You can use named arguments in the format specifier by appending a `$`.
    println!("{number:0>width$}", number=1, width=5);

     #[allow(dead_code)] // disable `dead_code` which warn against unused module
    struct Structure(i32);

    // This will not compile because `Structure` does not implement
    // fmt::Display.
    // println!("This struct `{}` won't print...", Structure(3));
    // TODO ^ Try uncommenting this line

    // For Rust 1.58 and above, you can directly capture the argument from a
    // surrounding variable. Just like the above, this will output
    // "    1", 4 white spaces and a "1".
    let number: f64 = 1.0;
    let width: usize = 5;
    println!("{number:>width$}");
}
