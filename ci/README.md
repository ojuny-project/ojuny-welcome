# ojuny-welcome CI targets

`ci/build` aggregates every derivation in `packages.<system>`.
`ci/checks` runs the product checks plus the checks in `tests/light-nix.nix`.
`ci/vmTests` runs the checks in `tests/heavy-nix.nix`.

Both target flakes expose one job per system: `hydraJobs.<system>.full` for
`x86_64-linux` and `aarch64-linux`.

## x86-only checks

`binary-url.json` records `"system": "x86_64-linux"`, and `nix/binary.nix`
asserts that the recorded system matches the requested system. The
`ojuny-welcome-binary` package is therefore exposed for `x86_64-linux` only.

`flake.8.1`, `flake.8.2`, `flake.8.3` and `flake.8.4` build a package through
`lib.mkBinary`. On `aarch64-linux` they assert that only an x86_64 binary is
recorded and skip the `lib.mkBinary` evaluation. Every other check runs on both
systems, and the Rust `package` output is aggregated for both.

## Run locally

Build the aggregate from inside the target directory:

```sh
cd ci/build
nix build .#hydraJobs.x86_64-linux.full
```

```sh
cd ci/checks
nix build .#hydraJobs.x86_64-linux.full
```

Use `aarch64-linux` in place of `x86_64-linux` for the other system. An aarch64
build needs an aarch64 builder in `nix.buildMachines`; evaluation does not.

## Check the target shape without building

```sh
nix eval --option allow-import-from-derivation true --option pure-eval true \
  --option flake-registry "" --no-write-lock-file \
  "git+file://$PWD?dir=ci/build#hydraJobs" --apply builtins.attrNames
```

```sh
nix eval --option allow-import-from-derivation true --option pure-eval true \
  --option flake-registry "" --no-write-lock-file \
  "git+file://$PWD?dir=ci/checks#hydraJobs" --apply builtins.attrNames
```

The result is `[ "aarch64-linux" "x86_64-linux" ]`.

## Lock file

`ci/<target>/flake.lock` is generated once with `nix flake lock` inside the
target directory. It locks `target` to `path:../..` with no `narHash`, `rev` or
`lastModified`, so a parent source change stays visible without a lock update.
Do not run `nix flake update` and do not edit the lock.
