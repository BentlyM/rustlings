fn vector_100 (n : i32) -> Vec<i32> {

    let mut b: Vec<i32> = [].to_vec();
    for i in 0..= n {
        b.push(i);
    }

    return b;
}

fn main() {
    // TODO: Create an array called `a` with at least 100 elements in it.
    // let a = ???

    let a = vector_100(100);

    if a.len() >= 100 {
        println!("Wow, that's a big array!");
    } else {
        println!("Meh, I eat arrays like that for breakfast.");
        panic!("Array not big enough, more elements needed");
    }
}
