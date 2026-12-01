#!/usr/bin/env bash
set -e

echo "==> Cleaning up service-mesh example from the framework..."

# 1. Remove examples/service-mesh directory
if [ -d "examples/service-mesh" ]; then
  rm -rf examples/service-mesh
  echo "Removed examples/service-mesh."
fi

# 2. Update root Cargo.toml to remove service-mesh member if present
# (Assuming Cargo.toml lists it under members or workspace)
if grep -q "examples/service-mesh" Cargo.toml; then
  # Use python or sed to remove the line safely
  python3 -c '
with open("Cargo.toml", "r") as f:
    content = f.read()
lines = content.splitlines()
new_lines = [l for l in lines if "examples/service-mesh" not in l]
with open("Cargo.toml", "w") as f:
    f.write("\n".join(new_lines) + "\n")
'
  echo "Removed examples/service-mesh from root Cargo.toml workspace members."
fi

echo "==> Framework has been cleaned into a pure starter base!"
echo "You can now implement your own domain modules in apps/ and crates/."
