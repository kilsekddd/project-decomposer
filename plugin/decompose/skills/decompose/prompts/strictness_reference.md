# Strictness and escape-hatch reference

Reference material, not a document to render. Read by the ARCHITECTURE and
omp-profile render steps and by the retrofit skill. Use only the sections for
languages the project actually uses. For a language not listed, apply the
same policy with that toolchain's strictest standard settings and say so.

**Default policy:** escape hatches (type/lint suppressions, `any`-style
types, unchecked unwraps, unsafe casts) are denied unless written in the
language's justified form: a named rule plus a reason, in a syntax the
tooling can check. Tests may use the idiomatic shortcuts listed per
language. Fix the design first; a justified suppression is the exception.

Prefer compiler and linter configuration over everything else: it is
deterministic, runs in CI, and works in every harness. The omp stream rules
at the end only catch unjustified suppression tokens while an agent writes
them.

## Rust

- `Cargo.toml` (or `[workspace.lints]` plus `lints.workspace = true` in
  each member):
  ```toml
  [lints.rust]
  unsafe_code = "forbid"   # drop this line if the project needs FFI/unsafe

  [lints.clippy]
  unwrap_used = "deny"
  expect_used = "deny"
  allow_attributes = "deny"
  allow_attributes_without_reason = "deny"
  undocumented_unsafe_blocks = "deny"
  ```
- `clippy.toml`: `allow-unwrap-in-tests = true`, `allow-expect-in-tests = true`.
- Gate: `cargo clippy --all-targets --all-features -- -D warnings`, `cargo fmt --check`, `cargo test`.
- Justified forms: `#[expect(clippy::lint_name, reason = "why")]` instead of
  `#[allow(...)]` (requires Rust 1.81+); every `unsafe` block preceded by
  `// SAFETY: why the invariants hold`.
- Tests: `unwrap`/`expect` allowed (via `clippy.toml`).

## TypeScript / JavaScript

- `tsconfig.json`: `"strict": true`, `"noUncheckedIndexedAccess": true`, `"noImplicitOverride": true`.
- ESLint (flat config) with typescript-eslint `strictTypeChecked`, plus:
  - `@typescript-eslint/no-explicit-any: "error"`
  - `@typescript-eslint/ban-ts-comment: ["error", { "ts-expect-error": "allow-with-description", "ts-ignore": true, "ts-nocheck": true, "minimumDescriptionLength": 10 }]`
  - `@eslint-community/eslint-comments/require-description: "error"`
  - `linterOptions: { reportUnusedDisableDirectives: "error" }`
- Validate untrusted data (HTTP bodies, files, env, storage) with a schema
  library at the boundary; never `as`-cast it into shape.
- Gate: `tsc --noEmit`, `eslint . --max-warnings 0`, the test runner.
- Justified forms: `// @ts-expect-error -- why`;
  `// eslint-disable-next-line rule-name -- why`.
- Tests: no exemption needed; build fixtures with typed factory helpers.

## Python

- `pyproject.toml`:
  ```toml
  [tool.pyright]
  typeCheckingMode = "strict"
  reportUnnecessaryTypeIgnoreComment = "error"
  enableTypeIgnoreComments = false   # forces rule-specific `# pyright: ignore[rule]`

  [tool.ruff.lint]
  extend-select = ["B", "UP", "PGH", "RUF", "ANN"]   # PGH003/PGH004: no blanket ignores; RUF100: no stale noqa; ANN401: no Any

  [tool.ruff.lint.per-file-ignores]
  "tests/**" = ["ANN"]
  ```
  mypy projects instead: `strict = true`, `warn_unused_ignores = true`,
  `enable_error_code = ["ignore-without-code"]`.
- Pydantic models (or dataclasses plus explicit parsing) at I/O and module
  boundaries; no untyped dicts crossing modules.
- Gate: `pyright`, `ruff check`, `ruff format --check`, `pytest`.
- Justified forms: `# pyright: ignore[reportXxx]  # why`;
  `# noqa: CODE  # why`; `Any` only with `# noqa: ANN401  # why`.
- Tests: annotations optional.

## Go

- golangci-lint with `errcheck`, `govet`, `staticcheck`, `forcetypeassert`,
  and `nolintlint` (`require-explanation: true`, `require-specific: true`).
- Gate: `go vet ./...`, `golangci-lint run`, `go test ./...`.
- Justified form: `//nolint:lintername // why` (nolintlint enforces both parts).

## Dart / Flutter

- `analysis_options.yaml`:
  ```yaml
  include: package:flutter_lints/flutter.yaml   # package:lints/recommended.yaml outside Flutter
  analyzer:
    language:
      strict-casts: true
      strict-inference: true
      strict-raw-types: true
  linter:
    rules:
      - avoid_dynamic_calls
      - always_declare_return_types
  ```
- `Map<String, dynamic>` for decoded JSON is idiomatic; convert it to typed
  models at the boundary. Don't ban `dynamic` outright.
- Gate: `dart analyze --fatal-infos` (or `flutter analyze --fatal-infos`), `dart test` / `flutter test`.
- Justified form: `// ignore: rule_name — why`. The analyzer does not check
  the reason; the omp rule and review do.

## C#

- `Directory.Build.props`: `<Nullable>enable</Nullable>`,
  `<TreatWarningsAsErrors>true</TreatWarningsAsErrors>`,
  `<AnalysisLevel>latest-recommended</AnalysisLevel>`,
  `<EnforceCodeStyleInBuild>true</EnforceCodeStyleInBuild>`; add
  StyleCop.Analyzers for SA1404 (suppressions need a justification).
- Gate: `dotnet build -warnaserror`, `dotnet test`.
- Justified forms: `[SuppressMessage("Category", "RuleId", Justification = "why")]`
  (never `#pragma warning disable`); `dynamic` only with a same-line
  `// dynamic: why` (e.g. COM interop); the `!` null-forgiving operator only
  with a same-line reason.

## C / C++

- Compiler: `-Wall -Wextra -Wpedantic -Werror` (MSVC `/W4 /WX`).
- `.clang-tidy`: `Checks: 'bugprone-*,cppcoreguidelines-*,modernize-*,performance-*'`, `WarningsAsErrors: '*'`.
- Gate: warnings-as-errors build, `clang-tidy`, `ctest`.
- Justified forms: `// NOLINT(check-name): why` / `// NOLINTNEXTLINE(check-name): why`;
  `reinterpret_cast`/`const_cast` only at hardware, ABI or I/O boundaries
  with a same-line `//` reason; `#pragma GCC diagnostic ignored "-Wx"` only
  inside push/pop with a same-line reason.

## omp stream rules (TTSR)

Only for the omp harness. Each block below is one complete rule file: copy
it verbatim to `.omp/rules/<name>.md` (project) or
`~/.omp/agent/rules/<name>.md` (user). The names are the same at both
levels on purpose: a project copy overrides the user copy instead of firing
twice.

These rules match only unjustified suppression tokens in edited source
files of that language. Everything a compiler or linter can catch with test
exemptions (unwrap, unsafe without SAFETY, `any`, dynamic calls) stays in
the lint config above; a regex sees only the edit, not the surrounding
file, and would fire on correct code. `repeatMode: after-gap` keeps a rule
live for the whole session (the default `once` would silence it after its
first hit). omp already ships `ts-no-any` for TypeScript. A repository
whose code is *about* suppressions (a linter, a defect detector) contains
these tokens as data; `/retrofit` tests each rule with
`omp ttsr scan --rule` before installing it and disables the ones that
fire on data.

Languages with a rule here: Rust, TypeScript/JavaScript, Python, Dart, C#,
C/C++. Go needs none (nolintlint enforces the justified form).

### rust-allow-attribute

````markdown
---
description: 'Rust lint suppressions must use #[expect(lint, reason = "...")]'
condition:
  - '#!?\[allow\('
scope: "tool:edit(*.rs), tool:write(*.rs)"
interruptMode: tool-only
repeatMode: after-gap
---
`#[allow(...)]` silences a lint with no reason and never reports when it stops being needed. Fix the code the lint flagged. If the lint is genuinely wrong here, write `#[expect(clippy::lint_name, reason = "why this is correct")]` instead.

If the match is an existing line you re-emitted unchanged, leave it and continue.
````

### ts-suppression

````markdown
---
description: TypeScript/ESLint suppressions need a description; never @ts-ignore or @ts-nocheck
condition:
  - '@ts-ignore'
  - '@ts-nocheck'
  - '(?m)@ts-expect-error\s*(?:\*/\s*)?$'
  - '(?m)eslint-disable(?:-next-line|-line)?\b(?![^\n]*\s--\s)'
scope: "tool:edit(*.{ts,tsx,mts,cts,js,jsx,mjs,cjs}), tool:write(*.{ts,tsx,mts,cts,js,jsx,mjs,cjs})"
interruptMode: tool-only
repeatMode: after-gap
---
Fix the type or lint error instead of silencing it. If a suppression is genuinely needed, use the justified form: `// @ts-expect-error -- why` or `// eslint-disable-next-line rule-name -- why`. Never `@ts-ignore` or `@ts-nocheck`.

If the match is an existing line you re-emitted unchanged, leave it and continue.
````

### python-blanket-suppression

````markdown
---
description: Python type/lint suppressions must name the rule and give a reason
condition:
  - '#\s*type:\s*ignore(?!\[)'
  - '#\s*pyright:\s*ignore(?!\[)'
  - '#\s*noqa(?!\s*:\s*[A-Z])'
  - '(?m)#\s*(?:type|pyright):\s*ignore\[[^\]\n]*\]\s*$'
  - '(?m)#\s*noqa:\s*[A-Z][A-Z0-9, ]*$'
scope: "tool:edit(*.py), tool:write(*.py), tool:edit(*.pyi), tool:write(*.pyi)"
interruptMode: tool-only
repeatMode: after-gap
---
Fix the typing or lint problem instead of silencing it. If a suppression is genuinely needed, name the rule and give the reason on the same line: `# pyright: ignore[reportXxx]  # why` or `# noqa: CODE  # why`. Blanket `# type: ignore` / `# noqa` are not allowed.

If the match is an existing line you re-emitted unchanged, leave it and continue.
````

### dart-unjustified-ignore

````markdown
---
description: Dart analyzer ignores must carry a same-line reason
condition:
  - '(?m)//\s*ignore(?:_for_file)?:\s*[a-z0-9_]+(?:\s*,\s*[a-z0-9_]+)*\s*$'
scope: "tool:edit(*.dart), tool:write(*.dart)"
interruptMode: tool-only
repeatMode: after-gap
---
Fix the analyzer finding instead of ignoring it. If an ignore is genuinely needed, give the reason on the same line: `// ignore: rule_name — why`.

If the match is an existing line you re-emitted unchanged, leave it and continue.
````

### csharp-unjustified-suppression

````markdown
---
description: C# suppressions need SuppressMessage with Justification; dynamic needs a reason
condition:
  - '#pragma\s+warning\s+disable'
  - '\[(?:assembly:\s*)?SuppressMessage\((?![^\]]*Justification\s*=)'
  - '(?m)^(?:(?!//)[^\n])*?\bdynamic\s+@?[A-Za-z_](?![^\n]*//\s*dynamic:)'
scope: "tool:edit(*.cs), tool:write(*.cs)"
interruptMode: tool-only
repeatMode: after-gap
---
Fix the analyzer warning or nullability contract instead of suppressing it. If a suppression is genuinely needed, use `[SuppressMessage("Category", "RuleId", Justification = "why")]`, never `#pragma warning disable`. Use concrete types instead of `dynamic`; where it is unavoidable (COM interop), add a same-line `// dynamic: why`.

If the match is an existing line you re-emitted unchanged, leave it and continue.
````

### cpp-unjustified-suppression

````markdown
---
description: C/C++ NOLINT and diagnostic pragmas must name the check and give a reason
condition:
  - '\bNOLINT(?:NEXTLINE|BEGIN)?\b(?!\()'
  - '(?m)\bNOLINT(?:NEXTLINE|BEGIN)?\([^)\n]*\)\s*(?:\*/\s*)?$'
  - '(?m)#\s*pragma\s+(?:GCC|clang)\s+diagnostic\s+ignored\s+"[^"\n]*"\s*$'
scope: "tool:edit(*.{c,cc,cpp,cxx,h,hh,hpp,hxx}), tool:write(*.{c,cc,cpp,cxx,h,hh,hpp,hxx})"
interruptMode: tool-only
repeatMode: after-gap
---
Fix the warning instead of silencing it. If a suppression is genuinely needed, name the check and give the reason: `// NOLINT(check-name): why`, or wrap `#pragma GCC diagnostic ignored "-Wx"  // why` in push/pop.

If the match is an existing line you re-emitted unchanged, leave it and continue.
````

### cpp-unjustified-cast

````markdown
---
description: reinterpret_cast/const_cast need a same-line reason
condition:
  - '(?m)^(?:(?!//)[^\n])*?\b(?:reinterpret_cast|const_cast)\s*<(?![^\n]*//)'
scope: "tool:edit(*.{cc,cpp,cxx,h,hh,hpp,hxx}), tool:write(*.{cc,cpp,cxx,h,hh,hpp,hxx})"
interruptMode: never
repeatMode: after-gap
---
`reinterpret_cast` and `const_cast` belong only at hardware, ABI or I/O boundaries. Prefer `std::bit_cast`, `std::as_bytes`/`std::span`, or fixing const-correctness. Where the cast is genuinely needed, add a same-line `// why` comment.
````
