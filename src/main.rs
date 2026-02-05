fn main() {
    println!("\n");

    let str_numbers: [&str; 12] = [
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
        "tenth", "eleventh", "twelfth",
    ];

    let twelve_phrase: [&str; 11] = [
        "Two turtle doves,",
        "Three French hens,",
        "Four calling birds,",
        "Five golden rings,",
        "Six geese a-laying,",
        "Seven swans a-swimming,",
        "Eight maids a-milking,",
        "Nine ladies dancing,",
        "Ten lords a-leaping,",
        "Eleven pipers piping,",
        "Twelve drummers drumming,",
    ];

    println!("Lyrics to The Twelve Days of Christmas (12 Days of Christmas).\n");

    for (index, &item) in str_numbers.iter().enumerate() {
        // begin
        if index == 0 {
            println!("On the first day of Christmas");
        } else {
            println!("On the {} day of Christmas,", item);
        }

        // middle
        println!("my true love sent to me");
        if index > 0 {
            for idx in (0..index).rev() {
                println!("{}", twelve_phrase[idx]);
            }
        }

        // close
        if index == 0 {
            println!("a partridge in a pear tree.");
        } else if index == 1 {
            println!("and a partridge in a pear tree.");
        } else if index != 11 {
            println!("And a partridge in a pear tree.");
        } else {
            println!("And a partridge in a pear tree!");
        }

        println!("\n")
    }

    println!("\n The End ... (0.0.2)\n");
}
