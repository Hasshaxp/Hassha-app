# Contributing

Thanks for helping. Issues and pull requests are welcome for all four SDKs, the CLIs, the docs and the curve vectors.

## Ground rules

- **The SDKs stay read-only.** A change that signs, sends or stores a key will not be merged.
- **The four SDKs agree.** A behaviour change lands in TypeScript, Python, Go and Rust together, with the same names
  (in each language's style), the same errors and the same CLI output.
- **The curve is exact.** Quotes are whole numbers in lamports and raw token units, rounded the way pump.fun's program
  rounds. Never introduce floating point into `curve` code.
- **Unknown stays unknown.** When the API answers null, the SDKs keep it null and the CLIs print a dash, never 0.

## Changing the curve math

1. Change `sdk/typescript/src/curve.ts` first; it is the reference.
2. Rebuild it and write the vectors again:
   ```sh
   cd sdk/typescript && npm install && npm run build && node ../../spec/generate-vectors.mjs
   ```
3. Make Python, Go and Rust pass the new `spec/curve-vectors.json`.
4. Say in the pull request why the numbers moved, with a quote from the live site if it is a launch case.

## Running every test

```sh
cd sdk/typescript && npm install && npm run build && npm test
cd sdk/python && python -m pytest -q
cd sdk/go && test -z "$(gofmt -l .)" && go vet ./... && go test ./...
cd sdk/rust && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

CI runs the same commands on every push and pull request, plus a check that `spec/curve-vectors.json` is exactly what
the TypeScript reference writes.

## Commits

Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `ci:`, `chore:`), one idea per commit, written in plain words.
