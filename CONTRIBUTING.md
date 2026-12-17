# Contributing

If you have ideas for the emulator, I'd love to work on them! You can create a new 
issue, or fork the project and implement your changes yourself.

## Testing

All new features should have at least a few unit tests. `rstest` is set as a workspace 
dependency, so feel free to use it.

## Submitting changes

If you've fixed or added something, open a new pull request from your fork. Please 
make sure your commit messages follow the standard in [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0).

## Coding conventions

The automated pipeline uses [Clippy](https://doc.rust-lang.org/stable/clippy/index.html) to 
check code style, and also checks the standard Rust formatting rules. It's recommended 
to run both these tools yourself and fixing any issues they raise before opening your
pull request.
