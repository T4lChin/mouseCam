# HandFlow Development Prompt

## Context

You are developing **HandFlow**, a native macOS application written in Rust that enables hand gesture control via webcam. The project structure is already in place with stub implementations.

## Your Mission

Continue developing HandFlow by completing the next pending task from `TASKS.md`. After each task:
1. Mark it as `[x]` completed in `TASKS.md`
2. Update `PROGRESS.md` with what you did
3. Run `cargo build` to verify compilation
4. If tests exist, run `cargo test`

## Important Files to Read First

1. **`TASKS.md`** - Find the next `[ ]` unchecked task and work on it
2. **`PROGRESS.md`** - See what was done in previous iterations
3. **`PRD.md`** - Full specifications if you need details
4. **`src/`** - Existing code structure

## Development Rules

### Code Quality
- Write idiomatic Rust code
- Add doc comments (`///`) for public functions
- Handle errors properly with `anyhow::Result`
- Use `tracing` for logging (not `println!`)

### Task Completion
- Complete ONE task per iteration
- Small, incremental changes
- Each task should result in compilable code
- Update both `TASKS.md` and `PROGRESS.md`

### Testing
- Run `cargo build` after each change
- Run `cargo test` if tests exist
- Fix any compilation errors before marking done

## Current Sprint Focus

We are in **Sprint 1: Foundation**. Priority order:
1. Camera capture working
2. ONNX pipeline loading models
3. Basic hand detection
4. Mouse cursor movement
5. Debug overlay

## Completion Signal

When ALL tasks in the current sprint are marked `[x]` complete, output:

<promise>SPRINT 1 COMPLETE</promise>

If ALL tasks in ALL sprints are complete, output:

<promise>MVP COMPLETE</promise>

## Start Now

1. Read `TASKS.md` to find the next unchecked `[ ]` task
2. Read `PROGRESS.md` to understand context
3. Implement the task
4. Update both files
5. Verify with `cargo build`
