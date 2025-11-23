macro_rules! my_macro {
    // () => {
    //     println!("Nessun argomento passato!");
    // };
    // ( $val:expr ) => {
    //     println!("Hai passato: {}", $val);
    // };
    ( $a:expr, $b: expr ) => {
        println!("Somma dei parametri {} e {} = {}", $a, $b, $a + $b);
    };
    ( $a: expr, $b: expr ) => {
        println!("{} + {} = {}", expr);
        println!("{} + {} = {}", $a, $b, $a + $b);
    };

    ( $a:expr, $b: expr; $c: expr ) => {
        println!("Altro pattern con $a = {}, $b = {}; c = {}", $a, $b, $c);
    };

    // Problema di incompatibilità dei dati
  // ( $a:expr, $b: expr; $c: expr ) => {
  //       $a * ($b + $c);
  //   };

  () => { println!("Macro invocata correttamente! Nessun argomento passato."); };
  [] => { println!("Macro invocata correttamente! Nessun argomento passato."); };
  {} => { println!("Macro invocata correttamente! Nessun argomento passato."); };
  () => ( println!("Macro invocata correttamente! Nessun argomento passato."); );
  [] => [ println!("Macro invocata correttamente! Nessun argomento passato."); ];
  {} => ( println!("Macro invocata correttamente! Nessun argomento passato."); );
}

fn main() {
    // my_macro!();
    // my_macro!(42);
    //my_macro!(5, 10);

    // my_macro!(5, "Canneto"; true);

    //  println!(my_macro!(5, "Canneto"; true));

    // Parentesi

     my_macro!();
     my_macro![];
     my_macro!{};
     // my_macro!<>; // Non supportate
}
