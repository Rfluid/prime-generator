# Prime Number Generator

A command-line tool developed in Rust for an individual project on Prime Numbers. This application implements algorithms for pseudorandom number generation and primality testing.

- **Pseudorandom Number Generators:**
    - `Xorshift`
    - `Linear Congruential Generator (LCG)`
- **Primality Tests:**
    - `Miller-Rabin`
    - `Fermat`

## Installation

### Prerequisites

You must have the Rust toolchain (including `rustc` and `cargo`) installed on your system. If you don't have it, you can install it from [rustup.rs](https://rustup.rs/).

### Installing from GitHub

You can install the `prime-generator` binary directly from the GitHub repository using `cargo`:

```bash
cargo install --git https://github.com/Rfluid/prime-generator
```

After the installation is complete, the `prime-generator` binary will be available in your Cargo bin path (`~/.cargo/bin/`).

Verify the installation by running:

```bash
prime-generator --version
```

## Usage

The tool is structured into two main commands: `generate` and `verify`. You can get help for any command by using the `--help` flag.

```bash
prime-generator --help
prime-generator generate --help
prime-generator verify --help
```

### Examples for the Assignment

Here are some examples tailored to the tasks required in the assignment description.

#### 1. Generating Pseudorandom Numbers (Task 2)

To generate pseudorandom numbers of different bit sizes, use the `generate random` subcommand.

**Example: Generate a single 128-bit number using Xorshift**

```bash
prime-generator generate random --algorithm xorshift --bit-size 128
```

**Example: Generate 10 numbers of 256 bits using LCG**

```bash
prime-generator generate random --algorithm lcg --bit-size 256 --quantity 10
```

**📊 For your report's performance table:**
To measure the generation time, use the `-v -v` flag. This will enable `DEBUG` level logs, showing the time taken for each number. You can redirect the main output to `/dev/null` if you only want to see the timing.

```bash
# This will print the number to stdout and the time to stderr
prime-generator -v generate random --algorithm xorshift --bit-size 4096
```

#### 2. Generating Prime Numbers (Task 3)

To generate prime numbers, use the `generate prime` subcommand. This command requires both a random algorithm (to find candidates) and a primality test algorithm (to verify them).

**Example: Generate a single 512-bit prime number**
The command will automatically print the found prime and the time it took to find it. This is exactly what you need for your report's table.

```bash
prime-generator generate prime --random-algorithm xorshift --primality-algorithm miller-rabin --bit-size 512
```

**Output example:**

```
10235035517911920531788237189961060935629967469279683593788151617463016075469994971546823345212944170932810469491200321266453426931167914075103956775641773
```

**automating the generation for all required bit sizes:**
You can use a simple shell loop to generate a prime for each required bit size and save the output to a log file.

```bash
#!/bin/bash
BIT_SIZES=(40 56 80 128 168 224 256 512 1024 2048 4096)
OUTPUT_FILE="prime_generation_log.txt"

echo "Starting prime generation..." > $OUTPUT_FILE

for bits in "${BIT_SIZES[@]}"; do
    echo "--- Generating ${bits}-bit prime ---" >> $OUTPUT_FILE
    prime-generator generate prime \
        --random-algorithm xorshift \
        --primality-algorithm miller-rabin \
        --bit-size "$bits" \
        >> $OUTPUT_FILE 2>&1 # Redirect both stdout and stderr to the file
done

echo "Done. Results saved in ${OUTPUT_FILE}"
```

#### 3. Verifying Primality of a Number

To check if one or more numbers are prime, use the `verify prime` subcommand.

**Example: Check a known prime, a large prime, and a composite number**

```bash
prime-generator verify prime --algorithm miller-rabin 17 99999999999999999989 18
```

**Output:**

```
17 is probably prime
99999999999999999989 is probably prime
18 is composite
```
