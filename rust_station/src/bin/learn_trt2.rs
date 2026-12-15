
fn main(){}

trait Construcao{
    fn nome(&self) -> String;
    fn idade(&self) -> i32;
    fn peso(&self) -> f64;
    fn metros_qd(&self) -> f64;
    fn endereço(&self) -> String;
    fn apresentacao(&self){
        println!("\
        |------{}\
        |------{}\
        |------{}\
        |------{}\
        |------{}\
        ",
        self.nome(),
        self.endereço(),
        self.idade(),
        self.metros_qd(),
        self.peso(),
        )
    }
}

struct Casa{
    idade:i32,
    nome:String,
    peso:f64,
    metros_qd:f64,
    endereço: String,
}

impl Construcao for Casa{
    fn nome(&self) -> String {
        todo!()
    }

    fn idade(&self) -> i32 {
        todo!()
    }

    fn peso(&self) -> f64 {
        todo!()
    }

    fn metros_qd(&self) -> f64 {
        todo!()
    }

    fn endereço(&self) -> String {
        todo!()
    }
}




