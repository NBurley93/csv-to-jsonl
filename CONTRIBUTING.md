# Contributing to CSV to JSONL Converter

Thank you for your interest in contributing! This document provides guidelines for contributing to the project.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/NBurley93/csv-to-jsonl.git`
3. Create a feature branch: `git checkout -b feature-name`
4. Make your changes
5. Run tests: `cargo test`
6. Format code: `cargo fmt`
7. Run linter: `cargo clippy`
8. Commit your changes: `git commit -am 'Add some feature'`
9. Push to the branch: `git push origin feature-name`
10. Create a Pull Request

## Development Setup

### Prerequisites

- Rust 1.70 or later
- Cargo

### Building

```bash
cargo build
```

### Running Tests

```bash
cargo test
```

### Running the Development Binary

```bash
cargo run -- input.csv output.jsonl
```

## Code Style

- Follow Rust standard formatting (`cargo fmt`)
- Pass all clippy lints (`cargo clippy`)
- Write clear, self-documenting code
- Add comments for complex logic

## Adding New Features

When adding a new feature:

1. **Add a flag** to the `Config` struct in `src/main.rs`
2. **Implement the logic** in the appropriate location
3. **Add tests** in the `examples/` directory
4. **Update documentation** in `README.md` and `agent_spec.md`
5. **Test thoroughly** with various input combinations

## Testing

- Add example CSV files to `examples/` directory
- Test with edge cases (empty files, special characters, large files)
- Verify backward compatibility
- Test flag combinations

## Documentation

- Update `README.md` for user-facing changes
- Update `agent_spec.md` for technical specifications so copilot knows what it's doing.
- Add examples for new features
- Keep documentation clear and concise

## Pull Request Guidelines

- Keep PRs focused on a single feature or fix
- Write clear commit messages
- Include tests for new functionality
- Update documentation as needed
- Maintain coding style

## Reporting Bugs

When reporting bugs, please include:

- Operating system and version
- Rust version
- Command used
- Expected behavior
- Actual behavior
- Sample input file (if possible)
- Error messages or output

## Feature Requests

Feature requests are welcome! Please:

- Check if the feature already exists
- Explain the use case
- Describe the expected behavior
- Consider implementation complexity
- Consider if feature is in-scope for this utility

## Code of Conduct

- Be respectful, and focus on building a better tool.
- Leave your ego at the door.

## Questions?

Feel free to open an issue for questions or discussions.

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
