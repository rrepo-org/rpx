# linux-distribution

Identify the Linux distribution and release from `os-release(5)`. Internal
workspace crate with `publish = false`; it has no dependencies besides
`thiserror` and knows nothing about package repositories.

```rust
use linux_distribution::{LinuxDistribution, OsRelease};

let release = OsRelease::parse("ID=ubuntu\nVERSION_CODENAME=noble\nUBUNTU_CODENAME=noble\n");
let distribution = LinuxDistribution::try_from(&release)?;
assert!(matches!(distribution, LinuxDistribution::Ubuntu(_)));
assert_eq!(distribution.codename().as_str(), "noble");
# Ok::<(), linux_distribution::DistributionError>(())
```

`LinuxDistribution::current()` reads `/etc/os-release`, or `/usr/lib/os-release`
when the first does not exist.

## Model

`LinuxDistribution` is a closed enum of the supported distributions, Ubuntu and
Debian, so code that maps distributions matches it exhaustively. The release is
an open `Codename`: whatever the system reports, checked to be lowercase ASCII
letters and digits starting with a letter. A new release needs no change here.
There is deliberately no list of releases, and nothing compares them.

Identification follows this order:

1. `UBUNTU_CODENAME`, when set and not empty, gives Ubuntu. Derivatives such as Linux Mint and
   Pop!_OS report their own `ID` and `VERSION_CODENAME` but name their Ubuntu
   base here.
2. `ID=ubuntu` or `ID=debian` selects the distribution, and `VERSION_CODENAME`
   the release.
3. Anything else, including a missing `ID` (which `os-release(5)` defines as
   `linux`), is `DistributionError::Unsupported`.

## Parsing

`OsRelease` follows the shell-compatible format of `os-release(5)`: `KEY=value`
lines, blank lines and `#` comments ignored, values in double quotes (a
backslash escapes `$`, `` ` ``, `"` and `\`), single quotes (taken literally), or
unquoted (a backslash escapes any character). Invalid lines, such as an
unterminated quote, are skipped. A key assigned twice keeps its last value.

The tests run against real `os-release` files from official container images;
see `tests/fixtures/README.md`.
