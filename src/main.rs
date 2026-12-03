mod hashing;

use std::{io::{self, Read}, string};
use serde::{Deserialize, Serialize};
use age;
use hashing::hash_pass;


struct User {
    user_name: String,
    auth_password: String,
}

fn create_user (userName: &str, authPassword: String) -> User {
    let new_user = User{
        user_name: String::from(userName),
        auth_password: String::from(authPassword),
    };

    new_user
}


impl User{

    

}



fn main() {
    loop{

        println!("==== Password Locker ====");
        println!("1. Create a new User");
        println!("2. Enter a new password for user");
        println!("3. Retrieve Password For User");
        println!("4. Delete Password For user");


        let mut choice = String::new();

        io::stdin()
            .read_line(&mut choice)
            .expect("could not read choice");    

        match choice.trim(){
            "1" => {
            println!("Enter the name for the user:");

            let mut user_name = String::new();

            io::stdin()
            .read_line(&mut user_name)
            .expect("could not read username"); 
            
            println!("enter the User's Password:");

            let mut password = String::new();

            io::stdin()
            .read_line(&mut password)
            .expect("could not read password"); 
            
            //create sha256 hash of password to not store plaintext 
            let hashed_pass = hash_pass(&password);
            
            println!("{:?}", &hashed_pass);
            
            create_user(&user_name, hashed_pass);
            
            }


         _ => {
            println!("Please enter one of the choices listed above")
         }
        }
    



    



    }  
}
