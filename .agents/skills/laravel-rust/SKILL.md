---
name: laravel-rust
description: Plan, implement, or review changes in this Laravel for Rust project when framework correctness and established Laravel for Rust conventions matter.
---

# Laravel for Rust Project Work

Use this skill for planned work as well as implementation and review. Keep changes idiomatic to the installed Laravel for Rust version and this application's established patterns.

## Before proposing an approach

1. Read the relevant project instructions and inspect nearby code, routes, migrations, and tests. Follow existing project conventions unless they conflict with the installed framework documentation.
2. Read the `writing-laravel-rust-apps` skill and use its `scripts/docs-path.sh` to locate the Markdown documentation bundled with the installed `laravel-rust` dependency. Read the relevant guide before proposing framework APIs. Confirm APIs, macros, feature requirements, and behavior there; do not transfer assumptions from Laravel PHP, another Rust framework, or a newer framework version.
3. For an area with a specialized project skill, read and follow it too: `database-and-models`, `validation-and-input`, `auth-and-authorization`, `queues-and-workflows`, `testing-laravel-rust-apps`, or `inertia-frontend`.
4. Propose the smallest conventional design that satisfies the request. Use the project's resource-oriented handlers, typed inputs, model/query patterns, migration rules, and frontend structure. Keep handlers lean and code close to its owning domain.

## Design constraints

- Prefer documented Laravel for Rust primitives and patterns already used in the project. If the docs do not establish that an approach is supported, investigate the installed crate source or examples before relying on it; do not invent framework APIs.
- Avoid unusual deviations, unnecessary dependencies, speculative abstractions, generic managers/repositories, duplicate ways to do the same thing, and unrelated cleanup. Introduce a new layer or pattern only when the requirement or existing architecture gives it a concrete purpose.
- Keep changes aligned with the user's requested scope. A plan should call out any unresolved framework detail and verify it before implementation rather than presenting a guess as settled.
- Preserve security boundaries: validate input and authorize protected actions separately; use documented framework mechanisms for authentication, authorization, configuration, and database access.
- Follow existing forward-only migration and test conventions. Do not alter already-applied migrations to retrofit a schema change.
- Do not add or run tests, formatters, linters, or builds unless the user asks for verification or the project instructions require it. When verification is requested, use the commands and patterns documented by the project.

## When guidance conflicts

Use this order: explicit user requirements, installed-version framework documentation, repository `AGENTS.md` and local conventions, then general Laravel for Rust guidance. If two documented project conventions conflict, inspect their usage and resolve the conflict in the smallest way that supports the requested change. Explain any necessary deviation briefly in the plan or final summary.
