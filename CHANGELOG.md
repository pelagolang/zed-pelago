# Changelog

## Unreleased

- A newer grammar: no more errors on a C variadic (`...`) or a labelled block used as a value.

- The Pelago colours of the VS Code extension, for `.pel` files only, once Zed's `semantic_tokens` is on (see the README). Keyword, operator and string shades need a `pelago` that reports the matching token modifiers.
- Snippets for functions, types and control flow.
- The run button of a `test` block found no tests: it now runs the package above the `tests/` folder.
- Debugging with `pelago dap`: breakpoints, stepping, the call stack and locals. Start it from the run buttons of `fn main` and `test` blocks, the new session dialog or `.zed/debug.json`. Needs a `pelago` with the `dap` command.
- Run buttons in the gutter for `fn main` and each `test` block, and tasks in the task picker (`task: spawn`): run, build, check, format and test (`pelago` must be on `PATH`).

## 0.1.0

- Highlighting, brackets, indents and outline follow the pinned `tree-sitter-pelago` grammar, which now parses braid types (`braid<A, B; N>`, `(a, b; N)`), `x!` / `x!!`, mode marks in function types, and colours the 128/256-bit integer and `float16`..`float256` types and the window type `[T..]`.
- Comment settings for the Pelago comment forms: `///` line, `///* *///` block, `//~` doc line.
- The language server starts `pelago lsp`; `pelago` must be on `PATH`.
- No theme is shipped: colours come from your Zed theme.

## 0.0.1

- First version: grammar pin, queries and language server hook (not published).
