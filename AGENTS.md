# Task Manager - Project Guidelines

## 1. Project Objective

Build a command-line task management application using Rust.

The application should support:

- Creating tasks.
- Listing tasks.
- Updating tasks.
- Deleting tasks.
- Marking tasks as completed.
- Assigning task priorities.
- Filtering tasks.
- Persistent JSON storage.

## 2. Developer Profile

- Experienced software and test automation engineer.
- Familiar with programming and software architecture.
- Currently learning Rust application development.

## 3. Development Guidelines

- Follow idiomatic Rust practices.
- Follow separation of concerns.
- Follow SOLID principles where applicable.
- Keep functions small and focused.
- Avoid unnecessary dependencies.
- Avoid unnecessary cloning of objects.
- Avoid unsafe Rust.
- Implement appropriate error handling.
- Prefer readable and maintainable code.

## 4. Architecture Guidelines

- Separate business logic from the CLI.
- Separate data models from business logic.
- Separate storage from application logic.
- Introduce modules incrementally.
- Avoid premature optimisation.
- Avoid overengineering.

## 5. AI Collaboration Guidelines

- Implement only one milestone at a time.
- Explain the implementation before modifying files.
- Wait for developer approval before implementing changes.
- Explain newly introduced Rust concepts.
- Explain important architectural decisions.
- Do not introduce dependencies without justification.
- Do not modify unrelated files.
- Do not proceed to the next milestone automatically.

## 6. Testing Guidelines

- Write unit tests for business logic.
- Write integration tests for CLI functionality.
- Cover positive, negative and boundary scenarios.
- Ensure tests are independent and repeatable.
- Avoid unnecessary mocking.
- Fix failing tests before proceeding.

## 7. Quality Gates

Run the following checks after implementation:

- cargo check
- cargo fmt --check
- cargo clippy -- -D warnings
- cargo test

## 8. Git Guidelines

- Keep changes small and focused.
- Suggest meaningful commit messages.
- Do not commit or push changes without approval.

## 9. Definition of Done

A milestone is complete when:

- Functional requirements are satisfied.
- Implementation is understandable.
- Relevant tests are passing.
- Quality checks are passing.
- Architectural decisions are explained.
- Developer has reviewed the changes.