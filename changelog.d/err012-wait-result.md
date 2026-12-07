kind: patch
---
The launcher now reads the result of `wait_for_daemon` and stops instead of connecting if it is false, so a connect can never start a bare `synapsed`. The result cannot be false today (no poll limit), so behaviour is unchanged. Clears the one ERR-012 portfolio finding (read from the CI run at ded19f5). Checked with `cargo clippy --workspace --all-targets -- -D warnings`.
