# pre-commit hook - Check Decrypted

A prek/pre-commit hook to ensure that no files are to found decrypted in a repository.
Check is done against the tracked Ragers config file (parsed from ragers-core) and ensures that no files defined in `src` are found.
