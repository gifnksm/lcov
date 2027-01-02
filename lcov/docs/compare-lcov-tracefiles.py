#!/usr/bin/env python3
"""Compare how two locally available LCOV executables rewrite tracefiles."""

import argparse
import base64
import difflib
import hashlib
import os
import re
import subprocess
import tempfile
from pathlib import Path


def fixtures(source):
    line = "int f(void) { return 0; }"
    source.write_text((line + "\n") * 20, encoding="utf-8")
    digest = hashlib.md5(line.encode()).digest()
    checksum = base64.b64encode(digest).decode().rstrip("=")

    def trace(records="", *, testcase="TN:probe\n", line_data="DA:10,1"):
        return f"{testcase}SF:{source}\n{records}{line_data}\nend_of_record\n"

    mcdc = (
        "MCDC:10,2,f,1,0,check(x, y)\n"
        "MCDC:10,2,t,0,0,check(x, y)\n"
        "MCDC:10,2,f,1,1,other\n"
        "MCDC:10,2,t,0,1,other\n"
        "MCF:99\nMCH:99\n"
    )
    return [
        ("baseline", "line", trace()),
        ("empty-test-name", "line", trace(testcase="TN:\n")),
        ("bare-tn", "line", trace(testcase="TN\n")),
        ("converted-test-name", "line", trace(testcase="TN:probe,diff\n")),
        ("comment", "comment", "#input comment\n" + trace()),
        ("legacy-function", "function", trace("FN:10,foo\nFNDA:1,foo\n")),
        (
            "function-end-line",
            "function",
            trace("FN:10,18,foo\nFNDA:1,foo\nFNF:99\nFNH:99\n"),
        ),
        (
            "grouped-function",
            "function",
            trace("FNL:0,10,18\nFNA:0,1,foo(int, int)\n"),
        ),
        (
            "branch",
            "branch",
            trace(
                "BRDA:10,0,0,1\nBRDA:10,0,1,0\nBRF:99\nBRH:99\n",
                line_data="DA:10,1\nLF:99\nLH:99",
            ),
        ),
        (
            "branch-expression",
            "branch",
            trace("BRDA:10,0,check(x, y),1\nBRDA:10,0,!check(x, y),0\n"),
        ),
        ("branch-flags", "branch", trace("BRDA:10,0,0,1\nBRDA:10,fU0,1,0\n")),
        ("mcdc", "mcdc", trace(mcdc)),
        ("mcdc-unreachable", "mcdc", trace(mcdc.replace("10,2,t,0,0", "10,U2,t,0,0"))),
        ("line-checksum", "checksum", trace(line_data=f"DA:10,1,{checksum}")),
    ]


def invoke(binary, args, workdir):
    return subprocess.run(
        [str(binary), *args],
        cwd=workdir,
        env={**os.environ, "LC_ALL": "C"},
        text=True,
        errors="replace",
        capture_output=True,
        check=False,
        timeout=30,
    )


def inspect(binary, workdir):
    version = invoke(binary, ["--version"], workdir)
    if version.returncode:
        raise RuntimeError(
            f"{binary} --version failed:\n{version.stderr or version.stdout}"
        )

    help_result = invoke(binary, ["--help"], workdir)
    help_text = help_result.stdout + help_result.stderr
    options = set(re.findall(r"--(?:\(no-\))?([a-z][a-z-]+)", help_text))
    if "add-tracefile" not in options:
        raise RuntimeError(f"{binary} does not advertise --add-tracefile")

    # Some releases accept these options without listing them in lcov --help.
    for option, values in (("mcdc-coverage", []), ("comment", ["output comment"])):
        if (
            invoke(binary, [f"--{option}", *values, "--version"], workdir).returncode
            == 0
        ):
            options.add(option)
    return (version.stdout or version.stderr).strip(), options


def rewrite(binary, options, case, workdir):
    name, kind, trace = case
    args = []
    if "config-file" in options:
        args.extend(["--config-file", "empty.lcovrc"])
    if "function-coverage" in options:
        args.append(
            "--function-coverage" if kind == "function" else "--no-function-coverage"
        )
        if name == "legacy-function" and "rc" in options:
            args.extend(["--rc", "derive_function_end_line=0"])
    if kind == "branch":
        if "branch-coverage" in options:
            args.append("--branch-coverage")
        elif "rc" in options:
            args.extend(["--rc", "lcov_branch_coverage=1"])
    if kind == "mcdc" and "mcdc-coverage" in options:
        args.append("--mcdc-coverage")
    if kind == "checksum" and "checksum" in options:
        args.append("--checksum")
    if kind == "comment" and "comment" in options:
        args.extend(["--comment", "output comment"])

    (workdir / "input.info").write_text(trace, encoding="utf-8")
    output = workdir / "output.info"
    output.unlink(missing_ok=True)
    result = invoke(binary, [*args, "-a", "input.info", "-o", "output.info"], workdir)
    records = (
        output.read_text(encoding="utf-8", errors="replace") if output.exists() else ""
    )
    if name == "baseline" and (
        result.returncode or "DA:10,1" not in records.splitlines()
    ):
        raise RuntimeError(
            f"{binary} failed the baseline rewrite:\n{result.stdout}{result.stderr}"
        )

    snapshot = f"exit status: {result.returncode}\n{records or '(no tracefile output)'}"
    if result.returncode:
        diagnostic = (
            (result.stderr or result.stdout).strip().replace(str(binary), "<lcov>")
        )
        snapshot += f"\ndiagnostics:\n{diagnostic}"
    return snapshot.replace(str(workdir), "<workdir>").splitlines()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("old", type=Path, help="path to the older LCOV executable")
    parser.add_argument("new", type=Path, help="path to the newer LCOV executable")
    parser.add_argument(
        "--show-matches",
        action="store_true",
        help="show the output for identical results",
    )
    args = parser.parse_args()
    binaries = [path.expanduser().absolute() for path in (args.old, args.new)]

    try:
        with tempfile.TemporaryDirectory(prefix="lcov-tracefiles-") as directory:
            workdir = Path(directory).resolve()
            (workdir / "empty.lcovrc").touch()
            tools = [inspect(binary, workdir) for binary in binaries]
            for label, binary, (version, _) in zip(("old", "new"), binaries, tools):
                print(f"{label}: {binary} ({version})")

            for case in fixtures(workdir / "example.c"):
                old, new = [
                    rewrite(binary, options, case, workdir)
                    for binary, (_, options) in zip(binaries, tools)
                ]
                print(f"\n{case[0]}:")
                if old == new:
                    print(f"  same result ({old[0]})")
                    if args.show_matches:
                        print("\n".join(f"  {line}" for line in old[1:]))
                else:
                    print(
                        "\n".join(
                            difflib.unified_diff(old, new, "old", "new", lineterm="")
                        )
                    )
    except (OSError, RuntimeError, subprocess.TimeoutExpired) as error:
        parser.exit(2, f"{parser.prog}: {error}\n")


if __name__ == "__main__":
    main()
