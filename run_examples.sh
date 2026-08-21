#!/bin/bash
set -eu

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
pushd "$root_dir" > /dev/null || exit 1

rust_examples_dir="crates/jinx/examples"
jinx_examples_dir="examples"

if [[ ! -d "$rust_examples_dir" ]]; then
  echo "Examples directory not found: $rust_examples_dir" >&2
  exit 1
fi

if [[ ! -d "$jinx_examples_dir" ]]; then
  echo "Examples directory not found: $jinx_examples_dir" >&2
  exit 1
fi

cargo build --examples
cargo build -p jinx-cli

shopt -s nullglob
rust_examples=("$rust_examples_dir"/*.rs)
jinx_examples=("$jinx_examples_dir"/*.jinx)

if [[ ${#rust_examples[@]} -eq 0 ]]; then
  echo "No examples found in $rust_examples_dir" >&2
  exit 1
fi

if [[ ${#jinx_examples[@]} -eq 0 ]]; then
  echo "No examples found in $jinx_examples_dir" >&2
  exit 1
fi

for example in "${rust_examples[@]}"; do
  name="$(basename "$example" .rs)"
  echo "==> Running $example"
  cargo run -q -p jinx --example "$name"
  echo
done

for example in "${jinx_examples[@]}"; do
  name="$(basename "$example" .jinx)"
  echo "==> Running $example"
  cargo run -q -p jinx-cli -- run "$example"
  echo
done

popd > /dev/null || exit 1