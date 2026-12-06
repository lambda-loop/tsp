#!/usr/bin/env python3

import json
from pathlib import Path
import shutil
import subprocess


TARGET = "wasm32-unknown-unknown"
ROOT = Path(__file__).resolve().parents[1]


def main():
    subprocess.run(
        ["cargo", "build", "--locked", "--release", "--target", TARGET],
        cwd=ROOT,
        check=True,
    )
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET],
        cwd=ROOT,
    ))
    miniquad = next(package for package in metadata["packages"] if package["name"] == "miniquad")
    miniquad_dir = Path(miniquad["manifest_path"]).parent
    wasm = Path(metadata["target_directory"]) / TARGET / "release" / "tsp.wasm"

    output = ROOT / "target" / "web"
    output.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(ROOT / "web" / "index.html", output / "index.html")
    shutil.copyfile(miniquad_dir / "js" / "gl.js", output / "miniquad.js")
    shutil.copyfile(miniquad_dir / "LICENSE-MIT", output / "miniquad-LICENSE-MIT.txt")
    shutil.copyfile(wasm, output / "tsp.wasm")
    print(f"Versão web em {output.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
