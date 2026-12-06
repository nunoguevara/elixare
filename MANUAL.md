# Manual
This manual will help and guide you through the process of writing your own custom extensions.

Building elixare from source is required to add custom extensions. See the [Building from Source](README.md#building-from-source) section in the README for instructions

## Important Notes
User's extensions take precedence over built-in language modules. So, if an extension has `--cpp` as a key, it would take the priority instead of
built-in `--cpp` argument. However, the four reserved utility commands (`--help/-h`, `--custom-lang/-cl`, `--lang/-l`, and `--version/-v`) always take precedence over custom extensions.
Furthermore, it's strongly advised to avoid duplicate identifiers.

### Requirements
- `rustc` v1.80.0
- `cargo`

### Terminology
- **Extensions**      :       Extensions are user-made contents or templates to extend the available language pools by editing the source code.
- **Entries**         :       Entries are defined or started with an open parenthesis, and ended with a close parenthesis followed by a comma. 

## Step 1
Navigate to the [custom folder](./src/languages/custom) inside `src/languages`, and you can find `mod.rs` where the custom registry is.
You can also find `example.rs` as an existing template with the documentation on how you can insert or add your own template. 

Inside of `mod.rs`:
```rust
/* You can add or append pub(super) mod your_boilerplate_name; so the register and the program
   recognizes it (NECESSARY). */
pub(super) mod example;

use std::collections::HashMap;

type Generator = fn() -> &'static str;

pub fn registry() -> HashMap<&'static str, Generator> {
    HashMap::from([
        /* You can add or append your boilerplate to the registry with the following format
           "--example" for the option or argument to invoke it
           "example::generate" for the function reference of the boilerplate template you've provided, 
           you may change the "example" to match your file name that defines the boilerplate 
           (NECESSARY). */
        ("--example", example::generate as Generator), 
    ])
}
```

Inside of `example.rs`:
```rust
// This is an example, you can just copy this file and modify it to your liking
// You can also remove these comments
pub(super) fn generate() -> &'static str {
// You can add your custom boilerplate between the r#" "#
// Example:
// r#"Top
// Middle
// Bottom"#
r#"

"#
}
```

## Step 2
After you found two of the files and verify the content, you can now copy the `example.rs` and rename it into `your_file.rs`
using `snake_case` as the naming convention. In this case, I'd name it as `my_rust.rs` 

## Step 3
After copying, you can open the file (in this case, it's `my_rust.rs`) and edit the empty lines between `r#"` and `"#` to add your custom
boilerplate. You can also remove the comments if you think it's a clutter (the ones started with `/`). For example:
```rust
pub(super) fn generate() -> &'static str {
r#"fn main() {
    println!("Hello world!");
}
"#
}
```
It doesn't have to be a boilerplate, so feel free to use it to generate your own template or artifact as long as it matches the expected function signature!

## Step 4
You can load your own template to the dedicated registry built for user extensions, it's located on [src/languages/custom/mod.rs](./src/languages/custom/mod.rs).
You can do it by adding `pub(super) mod your_filename_without_file_extension;` on top of the `mod.rs` like this:
```rust
pub(super) mod example;
pub(super) mod my_rust;

use std::collections::HashMap;

type Generator = fn() -> &'static str;

pub fn registry() -> HashMap<&'static str, Generator> {
    HashMap::from([
        ("--example", example::generate as Generator), 
    ])
}
```

## Step 5
Now we get into the most crucial part, after loading your own template to the registry, you have to register your template into the registry by appending an entry
to the pre-existing HashMap, for example:
```rust
pub(super) mod example;
pub(super) mod my_rust;

use std::collections::HashMap;

type Generator = fn() -> &'static str;

pub fn registry() -> HashMap<&'static str, Generator> {
    HashMap::from([
        ("--example", example::generate as Generator), 
        ("--my_rust", my_rust::generate),
    ])
}
```
Here I don't need to add "as Generator" since the first entry already has it, but if you are going to remove `example`, you need to add `as Generator` to your top-most entry. You also need to add a comma after every entry, even for the last one.

If we look closer at the code, `("--my_rust", my_rust::generate)`, each part has its own functionality:
`"--my_rust"` here defines the key, the command, or the specific argument, allowing you to run it with `elixare --my_rust file.rs`.
Meanwhile, `my_rust::generate` is defined as `mod_name::function`, which basically calls a function from a specific module (in this case, `generate` from `my_rust.rs`) to run.

## Step 6
For the last step, you have to navigate to the repo's root directory.
Then, you can build and install it with cargo:
```shell
cargo install --path .
```
If the steps are being done properly, your custom extension is built into the binary, and you can pass it as an argument.
