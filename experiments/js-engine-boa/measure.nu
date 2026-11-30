#!/usr/bin/env nu

def --wrapped checked [...args: string]: nothing -> string {
    let result = run-external ...$args | complete
    if $result.exit_code != 0 {
        error make {msg: $"($args.0) failed:\n($result.stderr)"}
    }
    $result.stdout | str trim
}

def bytes [file: path]: nothing -> int {
    ls --all $file | get 0.size | into int
}

def sizes [binary: path, work: path]: nothing -> record {
    let archive = $work | path join 'binary.zip'
    rm --force $archive
    checked /usr/bin/ditto -c -k $binary $archive | ignore
    {
        binary_bytes: (bytes $binary)
        zip_bytes: (bytes $archive)
    }
}

def build [work: path, label: string, flags: list<string>]: nothing -> string {
    let target = $work | path join target $label
    print --stderr $"Building ($label)…"
    (checked
        cargo
        build
        --release
        --locked
        --manifest-path
        ($env.FILE_PWD | path join bench Cargo.toml)
        --target-dir
        $target
        ...$flags
    ) | ignore
    $target | path join release
}

def main [
    --samples: int = 2000 # Calls per mode, in fresh engines and again in one reused engine.
    --cold-runs: int = 200 # Fresh processes per mode.
]: nothing -> record {
    if (checked /usr/bin/uname -sm) != 'Darwin arm64' {
        error make {msg: 'This experiment requires an Apple silicon Mac.'}
    }
    let work = mktemp --directory | path expand
    let quickjs = [z s 2 3] | each {|level|
        let opt = if $level in [z s] { $'"($level)"' } else { $level }
        {
            label: $"quickjs-O($level)"
            engine: quickjs
            flags: [--config $"profile.release.package.rquickjs-sys.opt-level=($opt)"]
        }
    }
    # Boa is Rust throughout, so its level is the whole profile's, and the baseline's with it.
    let boa = [z s 2 3] | each {|level|
        let opt = if $level in [z s] { $'"($level)"' } else { $level }
        {
            label: $"boa-O($level)"
            engine: boa
            flags: [--config $"profile.release.opt-level=($opt)"]
        }
    }
    let mimalloc = {
        label: boa-O3-mimalloc
        engine: boa
        flags: [--config 'profile.release.opt-level=3' --features mimalloc]
    }
    # Every build comes before any timing, so no compiler competes with a measured run.
    let built = $quickjs | append $boa | append $mimalloc | each {|variant|
        $variant | insert dir (build $work $variant.label $variant.flags)
    }
    let variants = $built | each {|variant|
        print --stderr $"Measuring ($variant.label)…"
        let baseline = sizes ($variant.dir | path join baseline) $work
        let binary = $variant.dir | path join $variant.engine
        let size = sizes $binary $work
        let load_before = checked /usr/sbin/sysctl -n vm.loadavg
        let bench = checked $binary all ($samples | into string) ($cold_runs | into string) | from json
        {
            label: $variant.label
            engine: $variant.engine
            size: ($size | merge {
                binary_increase_bytes: ($size.binary_bytes - $baseline.binary_bytes)
                zip_increase_bytes: ($size.zip_bytes - $baseline.zip_bytes)
            })
            load_average_before: $load_before
            load_average_after: (checked /usr/sbin/sysctl -n vm.loadavg)
            bench: $bench
        }
    }
    let result = {
        metadata: {
            engines: 'rquickjs 0.14.0 (QuickJS-ng 0.16.2), boa_engine 0.22.0 without default features'
            profile: 'fat LTO; one codegen unit; stripped; Rust opt-level z unless the label says otherwise'
            bench_lock_sha256: (
                open --raw ($env.FILE_PWD | path join bench Cargo.lock)
                | hash sha256
            )
            rustc: (checked rustc --version)
            cc: (checked cc --version)
            macos: (checked /usr/bin/sw_vers)
            hardware: (checked /usr/sbin/sysctl -n machdep.cpu.brand_string)
        }
        variants: $variants
    }
    let file = $work | path join results.json
    $result | to json --tabs 1 | save $file
    {results: $file}
}
