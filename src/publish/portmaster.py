#!/usr/bin/env python3
# Run this in the project root.
import subprocess, shutil, pathlib, sys

assert(pathlib.Path("Cargo.toml").is_file())

build_path = "build_temp/"
package_name = "ambadash_portmaster"

shutil.copytree("src/publish/portmaster/", build_path)
try: 
    shutil.copy2("target/aarch64-unknown-linux-gnu/release/ambadash", build_path+"ambadash/ambadash")
    shutil.copytree("data/", build_path+"ambadash/data/")
    shutil.copytree("doc/licenses/", build_path+"ambadash/licenses/")
    shutil.make_archive("target/"+package_name, "zip", build_path)
finally:
    shutil.rmtree(build_path)

print("All done!", file=sys.stderr)
