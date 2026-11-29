#!/usr/bin/env python3
"""Qualify the drafts in a disposable migration of the working tree."""

import argparse
from pathlib import Path
import re
import shutil
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parent.parent


def replace_once(path, marker, replacement):
    contents = path.read_text()
    if contents.count(marker) != 1:
        raise ValueError(f"{path.name}: expected one migration marker {marker!r}")
    path.write_text(contents.replace(marker, replacement, 1))


def insert_after(path, marker, text):
    replace_once(path, marker, marker + text)


def append(path, text):
    with path.open("a") as file:
        file.write(text)


def migrate(root):
    implementations = root / "drafts/sentences"
    fixtures = root / "drafts/tests"
    codes = sorted(path.stem for path in implementations.glob("*.rs"))
    if not codes or set(codes) != {path.stem for path in fixtures.glob("*.rs")}:
        raise ValueError("each draft needs one implementation and one test file")

    manifest = root / "Cargo.toml"
    insert_after(manifest, "[features]\n", "".join(f"{code} = []\n" for code in codes))
    # Keep the isolated build simple. Category assignment belongs to integration.
    insert_after(manifest, "nmea = [\n", "".join(f'    "{code}",\n' for code in codes))

    lib = root / "src/lib.rs"
    insert_after(lib, '            feature = "nmea",\n',
                 "".join(f'            feature = "{code}",\n' for code in codes))
    append(lib, "\n#[cfg(test)]\nextern crate self as nmea_0183_rs;\n")

    registration = []
    dispatch_tests = ["use nmea_0183_rs::{NmeaSentence, parse_frame};\n"]
    for code in codes:
        module = "r#gen" if code == "gen" else code
        variant = code.capitalize()
        implementation = root / f"src/nmea/sentences/{code}.rs"
        test = root / f"tests/nmea/{code}.rs"
        if implementation.exists() or test.exists():
            raise ValueError(f"{code.upper()}: migration would overwrite an existing sentence")
        (implementations / f"{code}.rs").rename(implementation)
        (fixtures / f"{code}.rs").rename(test)
        fixture = re.search(rf'\$[A-Za-z0-9]{{2}}{code.upper()},[^"\\*\r\n]*\*[0-9A-Fa-f]{{2}}',
                            test.read_text())
        if fixture is None:
            raise ValueError(f"{code.upper()}: supply a checksum-bearing frame fixture")

        gate = f'#[cfg(feature = "{code}")]'
        append(root / "src/nmea/sentences/mod.rs",
               f"\n{gate}\nmod {module};\n{gate}\npub use {module}::*;\n")
        registration.append(f'        ["{code}", {variant}, "{code.upper()}"],\n')
        append(root / "tests/nmea.rs", f'\n{gate}\n#[path = "nmea/{code}.rs"]\nmod {module};\n')
        append(lib, f'\n#[cfg(all(test, feature = "{code}"))]\n'
                    f'#[path = "../tests/nmea/{code}.rs"]\nmod draft_unit_{code};\n'
                    f'\n#[cfg(all(test, feature = "{code}"))]\n'
                    f'#[test]\nfn draft_unit_{code}_empty_fields() {{\n'
                    f'    use nmea::sentences::{variant};\n'
                    f'    assert_eq!({variant}::parse(&[]), {variant}::default());\n'
                    '}\n')

        dispatch_tests.append(f'''
#[test]
fn {code}_migration() {{
    let frame = parse_frame("{fixture[0]}").expect("fixture checksum");
    let sentence = NmeaSentence::parse(&frame);
    #[cfg(feature = "{code}")]
    {{
        use nmea_0183_rs::nmea::sentences::{variant};
        assert_eq!(sentence, NmeaSentence::{variant}({variant}::parse(&frame.fields)));
        let wire = sentence.to_sentence(frame.talker).expect("encode via public variant");
        let encoded = parse_frame(&wire).expect("encoded frame");
        assert_eq!(NmeaSentence::parse(&encoded), sentence);
    }}
    #[cfg(not(feature = "{code}"))]
    assert!(matches!(sentence, NmeaSentence::Unknown {{ .. }}));
}}
''')

    insert_after(root / "src/nmea/mod.rs", "nmea_sentences![\n    standard: [\n",
                 "".join(registration))
    (root / "tests/draft_migration.rs").write_text("".join(dispatch_tests))
    return codes


def cargo(root, *args, check=True):
    return subprocess.run(["cargo", *args], cwd=root, check=check)


def test_migration(root, codes):
    print(f"Unit tests and migration for {len(codes)} drafts", flush=True)
    cargo(root, "test", "--offline", "--all-features", "--lib", "draft_unit_")
    cargo(root, "test", "--offline", "--all-features", "--test", "nmea", "--test", "draft_migration")
    for code in codes:
        cargo(root, "check", "--offline", "--quiet", "--lib", "--no-default-features",
              "--features", code)
    print(f"Independent feature builds passed for {len(codes)} drafts", flush=True)
    # GGA keeps the public NMEA dispatcher available with every draft feature disabled.
    cargo(root, "test", "--offline", "--no-default-features", "--features", "gga",
          "--test", "draft_migration")


def mutations(root, codes):
    # cargo-mutants cannot discover the module declaration inside nmea_item!.
    # This phase builds all features, so the outer feature gate has no effect.
    replace_once(root / "src/lib.rs", "nmea_item! { pub mod nmea; }", "pub mod nmea;")
    files = {f"src/nmea/sentences/{code}.rs" for code in codes}
    options = ["mutants", "--no-config", "--all-features", "-C=--offline", "--colors=never",
               *(f"--file={file}" for file in sorted(files))]
    listing = subprocess.check_output(["cargo", *options, "--list"], cwd=root, text=True)
    found = {line.split(":", 1)[0] for line in listing.splitlines() if line.startswith("src/")}
    if found != files:
        raise ValueError(f"no mutation candidates for {', '.join(sorted(files - found))}")
    result = cargo(root, *options, "--", "--lib", "--test", "draft_migration", check=False)
    for name in ("missed", "timeout", "unviable"):
        path = root / "mutants.out" / f"{name}.txt"
        if path.is_file():
            lines = path.read_text().splitlines()
            print(f"{name}: {len(lines)}", flush=True)
            if name != "unviable" and lines:
                print("\n".join(lines), flush=True)
    return result.returncode


def copy_workspace(root):
    for directory in ("src", "tests", "drafts"):
        shutil.copytree(ROOT / directory, root / directory)
    for name in ("Cargo.toml", "Cargo.lock"):
        if (ROOT / name).is_file():
            shutil.copy2(ROOT / name, root / name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mutations", action="store_true", help="also run cargo-mutants")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="nmea-draft-check-") as directory:
        root = Path(directory)
        copy_workspace(root)
        codes = migrate(root)
        test_migration(root, codes)
        return mutations(root, codes) if args.mutations else 0


if __name__ == "__main__":
    raise SystemExit(main())
