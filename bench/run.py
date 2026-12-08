import argparse
import pathlib
import statistics
import subprocess
import sys
import time

CASES = pathlib.Path(__file__).parent / "cases"


def run_once(binary, script):
    start = time.perf_counter()
    done = subprocess.run([binary, "run", str(script)], capture_output=True, text=True)
    elapsed = time.perf_counter() - start
    if done.returncode != 0:
        sys.exit(f"{binary} failed on {script.name}:\n{done.stderr}")
    return elapsed, done.stdout.strip()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binaries", nargs="+", help="name=path, the first one is the baseline")
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--only", default="")
    args = parser.parse_args()

    named = [item.split("=", 1) for item in args.binaries]
    wanted = {name for name in args.only.split(",") if name}
    scripts = [path for path in sorted(CASES.glob("*.luau")) if not wanted or path.stem in wanted]

    header = ["case"] + [name for name, _ in named] + [f"{name} speedup" for name, _ in named[1:]]
    print("| " + " | ".join(header) + " |")
    print("|" + "---|" * len(header))

    for script in scripts:
        runs = args.runs * 6 if script.stem == "startup" else args.runs
        times = {name: [] for name, _ in named}
        outputs = {}
        for _ in range(runs):
            for name, binary in named:
                elapsed, output = run_once(binary, script)
                times[name].append(elapsed)
                outputs[name] = output
        if len(set(outputs.values())) != 1:
            sys.exit(f"outputs differ on {script.name}: {outputs}")
        medians = {name: statistics.median(values) for name, values in times.items()}
        base = medians[named[0][0]]
        row = [script.stem] + [f"{medians[name] * 1000:.0f} ms" for name, _ in named]
        row += [f"{base / medians[name]:.2f}x" for name, _ in named[1:]]
        print("| " + " | ".join(row) + " |", flush=True)


if __name__ == "__main__":
    main()
