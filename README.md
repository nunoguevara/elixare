# elixare
An extensible, lightweight, and zero-third-party-dependency CLI tool for generating individual files from static templates or boilerplate.

![CLI Demo](misc/elixare.gif)

![GitHub Tag](https://img.shields.io/github/v/tag/nunoguevara/elixare?style=flat-square&label=version)
![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/nunoguevara/elixare/release.yml?style=flat-square)
![GitHub License](https://img.shields.io/github/license/nunoguevara/elixare?style=flat-square&logo=Apache&logoColor=%23D22128)

## Features
- Zero third-party dependencies
- Built-in language templates
- Custom template extensions
- File generation
- Stdout support
- Protection against overwriting existing file

## Limitations
- Not a full-fledged scaffolding CLI app
- Limited to single-file creation rather than a complete project structure
- Limited to static text format rather than dynamic

## Installation
For the installation, you'll need:
- `rustc` (v1.80.0+)
- `cargo`

To install it, you can use the following methods below:
### Cargo
```shell
cargo install elixare
```

### Building from Source
```shell
git clone --depth 1 https://github.com/nunoguevara/elixare.git
cd elixare
cargo install --path .
```

## Usage
You can use it to generate a single file with the chosen template:
```shell
elixare --js script.js
```
Or output it into stdout to support redirecting and piping using `-` as the file name:
```shell
elixare --js - > script.js
```
```shell
elixare --js - | cat
```

## Extension
For further info, you may refer to [the manual](./MANUAL.md)

## Development Status
This project is currently in early development. Its core functionality is available, but the project is still evolving.

If you have feedback or found a bug, you may open an issue or contribute directly. 
All forms of contributions are welcome!

