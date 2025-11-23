macro_rules! say_hello {
  () => { "Hello" };
  (something 4 u @u32@) => {
    println!("You are writing nosense here.")
  }
}

fn main() {
  println!("{}", say_hello!());
  say_hello!(something 4 u @u32@);
}
