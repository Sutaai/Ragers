# Settings
Output ../docs/assets/demo.gif

Require ragers
Require age-keygen
Require ls
Require bat

Set Shell "bash"
Set FontSize 14
Set Width 1050
Set Height 450

# Basic presentation

Type '# This is Ragers - A tool to encrypt/decrypt files stored in repositories' Enter
Sleep 500ms
Type '# It works by defining which files you wish to encrypt in ".ragers.yaml", with whom, and how' Enter
Sleep 500ms

# .ragers.yaml

Type '# First, define your file in ".ragers.yaml"...' Enter
Type 'bat .ragers.yaml'
Enter
Sleep 3

# password.txt

Type "ls password*"
Enter
Type 'bat password.txt'
Enter
Sleep 2
Type '# Nothing fancy here, but this could be any sensible file you wish to commit' Enter

# ragers encrypt

Type "# Let's encrypt the file now!"
Enter
Type 'ragers encrypt'
Enter
Sleep 750ms
Type y
Enter

# password.txt.age

Sleep 1

Type "# Done! Our file has been encrypted now"
Enter
Type "ls password*"
Enter
Sleep 1
Type "bat password.txt.age"
Enter
Sleep 2

# Present identity

Type '# To decrypt, you need to use your private key/identity. By default, it must be set in a file called ".identity"'
Enter
Type '# That file must absolutely not be committed and remain secret! Obviously.'
Enter
Type "bat .identity"
Enter
Sleep 500ms

# ragers decrypt
Type "ragers decrypt"
Enter
Sleep 500ms
Type y
Enter

# Show decrypted password.txt

Sleep 1
Type "# Finally, our file is decrypted"
Enter
Type "ls password*"
Enter
Sleep 250ms
Type "bat password.txt"
Enter

# End

Sleep 5
