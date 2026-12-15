
struct Person{
    idade:i32,
    nome: String,
}

impl Person{
    fn new(idade: i32, nome: String) ->  Self{
        Self{idade, nome}
    }

    fn apresentacao(&self){
        println!(
            "Meu nome é {} e possuo {} anos de idade.",
            self.nome, self.idade);
    }
}

fn main(){
    let p = Person::new(21,String::from("Eduardo"));
    p.apresentacao();

}