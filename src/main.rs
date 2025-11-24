macro_rules! input {
  ($t: ty) => {
    {
      let mut n = String::new();
      std::io::stdin().read_line(&mut n).expect("Failed to read input");
      
      let n: $t = n.trim().parse().expect("Invalid input");
      println!("You wrote {n}");
      n
    }
  };
}

macro_rules! add_as {
    ($a: expr, $b: expr, $typ: ty) => {
        $a as $typ + $b as $typ
    };
}


macro_rules! increment {
  ($var: ident) => {
        $var = $var + 1
    };
}

macro_rules! create_function {
    ($func_name:ident, $input:ident, $type:ty) => {
        fn $func_name($input: $type) {
            println!(
                "You created a function{:?} with an input named {:?}",
                stringify!($func_name),
                stringify!($input)
            );
        }
    };

    ($func_name:ident, $input:ident, $param_type:ty, $type_out:ty, $body:expr) => {
        fn $func_name($input: $param_type) -> $type_out {
            println!(
                "You created a function{:?} with an input named {:?}",
                stringify!($func_name),
                stringify!($input)
            );
            $body
        }
    };
}

create_function!(created_fn_1, message, &str);
create_function!(created_fn_2, num, i32);

create_function!(created_fn_3, message, &str, &str, message);
create_function!(created_fn_4, num, i32, bool, num > 10);

fn main() {
 // println!("Please enter a floating point number");
 // let _some_input = input!(f32);

 // println!("{}", add_as!(15.2, 2.3, f32));

 //  let mut x = 10;
 //  increment!(x);
 //  println!("Value is {:?}", x);
  

  created_fn_1("Function 1 created from created_function! macro");
  created_fn_2(20);
  
  println!("created_fn_3 output: {:?}", created_fn_3("ciao"));
  println!("created_fn_4 output: {:?}", created_fn_4(20));
}
