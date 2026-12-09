use linux_distribution::{Codename, DistributionError, LinuxDistribution, OsRelease};

fn distribution(fixture: &str) -> Result<LinuxDistribution, DistributionError> {
    LinuxDistribution::try_from(&OsRelease::parse(fixture))
}

fn codename(value: &str) -> Codename {
    value.parse().unwrap()
}

#[test]
fn identifies_ubuntu_releases() {
    for (fixture, release) in [
        (include_str!("fixtures/ubuntu-jammy"), "jammy"),
        (include_str!("fixtures/ubuntu-noble"), "noble"),
        (include_str!("fixtures/ubuntu-resolute"), "resolute"),
    ] {
        assert_eq!(
            distribution(fixture),
            Ok(LinuxDistribution::Ubuntu(codename(release)))
        );
    }
}

#[test]
fn identifies_debian_releases() {
    assert_eq!(
        distribution(include_str!("fixtures/debian-trixie")),
        Ok(LinuxDistribution::Debian(codename("trixie")))
    );
    assert_eq!(
        distribution(include_str!("fixtures/debian-forky-sid")),
        Ok(LinuxDistribution::Debian(codename("forky")))
    );
}

#[test]
fn rejects_unsupported_distributions() {
    for (fixture, id) in [
        (include_str!("fixtures/rocky-9"), "rocky"),
        (include_str!("fixtures/alpine-3.22"), "alpine"),
    ] {
        assert_eq!(
            distribution(fixture),
            Err(DistributionError::Unsupported { id: id.to_owned() })
        );
    }
}

#[test]
fn ubuntu_derivatives_resolve_to_their_ubuntu_release() {
    let mint = r#"NAME="Linux Mint"
VERSION="22.1 (Xia)"
ID=linuxmint
ID_LIKE="ubuntu debian"
PRETTY_NAME="Linux Mint 22.1"
VERSION_ID="22.1"
VERSION_CODENAME=xia
UBUNTU_CODENAME=noble
"#;
    assert_eq!(
        distribution(mint),
        Ok(LinuxDistribution::Ubuntu(codename("noble")))
    );
}

#[test]
fn a_new_release_needs_no_change() {
    let release = "ID=ubuntu\nVERSION_CODENAME=stonking\nUBUNTU_CODENAME=stonking\n";
    assert_eq!(
        distribution(release),
        Ok(LinuxDistribution::Ubuntu(codename("stonking")))
    );
}

#[test]
fn reports_missing_and_invalid_codenames() {
    for release in [
        "ID=debian\nVERSION_ID=13\n",
        "ID=debian\nVERSION_CODENAME=\n",
    ] {
        assert_eq!(
            distribution(release),
            Err(DistributionError::MissingCodename)
        );
    }
    assert_eq!(
        distribution("ID=debian\nVERSION_CODENAME=trixie\nUBUNTU_CODENAME=\n"),
        Ok(LinuxDistribution::Debian(codename("trixie")))
    );
    assert_eq!(
        distribution("ID=linux\n"),
        Err(DistributionError::Unsupported {
            id: "linux".to_owned()
        })
    );
    assert_eq!(
        distribution("VERSION_CODENAME=noble\n"),
        Err(DistributionError::Unsupported {
            id: "linux".to_owned()
        })
    );
    for invalid in ["Noble", "noble-x86_64", "../noble", "noble/x", "1noble"] {
        assert!(
            matches!(
                distribution(&format!("ID=ubuntu\nVERSION_CODENAME=\"{invalid}\"\n")),
                Err(DistributionError::InvalidCodename(error)) if error.value == invalid
            ),
            "{invalid:?}"
        );
    }
}

#[test]
fn codename_accessor_and_display() {
    let ubuntu = LinuxDistribution::Ubuntu(codename("noble"));
    assert_eq!(ubuntu.codename().as_str(), "noble");
    assert_eq!(ubuntu.codename().to_string(), "noble");
    assert_eq!(codename("trixie13").as_ref(), "trixie13");
}
