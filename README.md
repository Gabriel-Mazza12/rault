Rault is my first large project written in rust. Eventually I hope to use it as my personal password vault to keep them local instead of trusting a third party provider to keep them safe.  

# The main functionality
The first version will be purely for the command line (with hopes of possibly adding a gui later). The main logic will be controlled by a match function that listens for user inputs. Current options including 

1. adding a user 
2. adding a password for a user
3. retrieving passwords
4. deleting users.


# Security functions

 As I go along with this project I hope to develop increasing levels of security (zeroing memory, increased encryption). However the prototype will create a strongly typed JSON blob which is then encrypted. This encrypted blob is then decrypted when a user wants to retrieve a password. 
Workflow: User is created with a hashed account password -> user enters password -> password is then serialized as json and encrypted -> encrypted blob is then decrypted and deserialized 
