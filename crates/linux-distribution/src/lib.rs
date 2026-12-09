//! Identify the Linux distribution and release from `os-release(5)`.
#![doc = include_str!("../README.md")]

mod os_release;

pub use os_release::{OS_RELEASE_PATHS, OsRelease, ReadError};

use std::{fmt, str::FromStr};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LinuxDistribution {
    Ubuntu(Codename),
    Debian(Codename),
}

impl LinuxDistribution {
    pub fn current() -> Result<Self, Error> {
        Ok(Self::try_from(&OsRelease::read()?)?)
    }

    pub fn codename(&self) -> &Codename {
        match self {
            Self::Ubuntu(codename) | Self::Debian(codename) => codename,
        }
    }
}

impl TryFrom<&OsRelease> for LinuxDistribution {
    type Error = DistributionError;

    fn try_from(release: &OsRelease) -> Result<Self, Self::Error> {
        let field = |key| release.get(key).filter(|value| !value.is_empty());
        if let Some(codename) = field("UBUNTU_CODENAME") {
            return Ok(Self::Ubuntu(codename.parse()?));
        }
        let id = release.get("ID").unwrap_or("linux");
        let distribution: fn(Codename) -> Self = match id {
            "ubuntu" => Self::Ubuntu,
            "debian" => Self::Debian,
            _ => {
                return Err(DistributionError::Unsupported { id: id.to_owned() });
            }
        };
        let codename = field("VERSION_CODENAME").ok_or(DistributionError::MissingCodename)?;
        Ok(distribution(codename.parse()?))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Codename(String);

impl Codename {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Codename {
    type Err = InvalidCodename;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let mut chars = value.chars();
        let valid = chars.next().is_some_and(|c| c.is_ascii_lowercase())
            && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        if valid {
            Ok(Self(value.to_owned()))
        } else {
            Err(InvalidCodename {
                value: value.to_owned(),
            })
        }
    }
}

impl AsRef<str> for Codename {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for Codename {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid release codename {value:?}: expected lowercase letters and digits")]
pub struct InvalidCodename {
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DistributionError {
    #[error("unsupported Linux distribution {id:?}")]
    Unsupported { id: String },
    #[error("os-release does not name the release in VERSION_CODENAME")]
    MissingCodename,
    #[error(transparent)]
    InvalidCodename(#[from] InvalidCodename),
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Read(#[from] ReadError),
    #[error(transparent)]
    Distribution(#[from] DistributionError),
}
