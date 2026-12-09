use super::*;
use linux_distribution::LinuxDistribution;
use target_lexicon::Architecture;

#[derive(Debug, Error)]
#[error("unsupported binary target or R version")]
pub struct RoutingError;

#[derive(Debug, Error)]
pub enum BinaryError {
    #[error(transparent)]
    Routing(#[from] RoutingError),
    #[error(transparent)]
    Request(#[from] reqwest_middleware::Error),
    #[error("binary file {0:?} is outside its repository directory")]
    InvalidFile(String),
}

#[derive(Debug, Error)]
pub enum BinaryPackagesError {
    #[error(transparent)]
    Routing(#[from] RoutingError),
    #[error(transparent)]
    Packages(#[from] PackagesError),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BinaryPlatform {
    Windows(Architecture),
    MacOs(Architecture),
    Linux(Architecture, LinuxDistribution),
}

/// The `Path` and `File` fields of a binary `PACKAGES` entry.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BinaryFile<'a> {
    pub path: Option<&'a str>,
    pub file: Option<&'a str>,
}

// Routing is shared by the binary artifact and its PACKAGES index.
fn directory(
    platform: &BinaryPlatform,
    r: &Version,
) -> Result<(Vec<String>, &'static str), RoutingError> {
    let series = format!("{}.{}", r.major(), r.minor());
    let version = (r.major(), r.minor());
    match platform {
        BinaryPlatform::Windows(Architecture::X86_64) if version >= (3, 0) => Ok((
            vec!["bin".into(), "windows".into(), "contrib".into(), series],
            "zip",
        )),
        BinaryPlatform::MacOs(arch) => {
            let platform = match arch {
                Architecture::Aarch64(_) if version >= (4, 6) => Some("sonoma-arm64"),
                Architecture::Aarch64(_) if version >= (4, 1) => Some("big-sur-arm64"),
                Architecture::X86_64 if version >= (4, 3) => Some("big-sur-x86_64"),
                Architecture::X86_64 if version >= (4, 0) => None,
                Architecture::X86_64 if version >= (3, 4) => Some("el-capitan"),
                _ => return Err(RoutingError),
            };
            Ok((
                [
                    Some("bin"),
                    Some("macosx"),
                    platform,
                    Some("contrib"),
                    Some(&series),
                ]
                .into_iter()
                .flatten()
                .map(str::to_owned)
                .collect(),
                "tgz",
            ))
        }
        BinaryPlatform::Linux(arch, distribution) => {
            let arch = match arch {
                Architecture::X86_64 => "x86_64",
                Architecture::Aarch64(_) => "aarch64",
                _ => return Err(RoutingError),
            };
            let codename = match distribution {
                LinuxDistribution::Ubuntu(codename) | LinuxDistribution::Debian(codename) => {
                    codename
                }
            };
            Ok((
                vec![
                    "bin".into(),
                    "linux".into(),
                    format!("{codename}-{arch}"),
                    "contrib".into(),
                    series,
                ],
                "tar.xz",
            ))
        }
        BinaryPlatform::Windows(_) => Err(RoutingError),
    }
}

impl Repository {
    /// Return an unconsumed binary response, resolving `file` like R's `download.packages`.
    #[tracing::instrument(name = "cran.binary", skip_all, fields(package))]
    pub async fn binary(
        &self,
        client: &ClientWithMiddleware,
        package: &str,
        version: impl AsRef<str>,
        platform: &BinaryPlatform,
        r: &Version,
        file: BinaryFile<'_>,
    ) -> Result<reqwest::Response, BinaryError> {
        let (segments, extension) = directory(platform, r)?;
        let mut url = self.base_url.clone();
        url.path_segments_mut()
            .expect("validated repository URL")
            .extend(segments);
        let default = format!("{package}_{}.{extension}", version.as_ref());
        let url = match (file.path, file.file) {
            (None, None) => {
                url.path_segments_mut()
                    .expect("validated repository URL")
                    .push(&default);
                url
            }
            (path, name) => {
                let name = name.unwrap_or(&default);
                let relative = match path {
                    Some(path) => format!("{path}/{name}"),
                    None => name.to_owned(),
                };
                url.path_segments_mut()
                    .expect("validated repository URL")
                    .push("");
                let mut listed = url
                    .join(&relative)
                    .map_err(|_| BinaryError::InvalidFile(relative.clone()))?;
                if listed.origin() != url.origin()
                    || !listed.path().starts_with(url.path())
                    || listed.path().len() == url.path().len()
                {
                    return Err(BinaryError::InvalidFile(relative));
                }
                if listed.query().is_none() {
                    listed.set_query(url.query());
                }
                listed
            }
        };
        Ok(client.get(url).send().await?)
    }

    #[tracing::instrument(name = "cran.binary_packages", skip_all)]
    pub async fn binary_packages(
        &self,
        client: &ClientWithMiddleware,
        platform: &BinaryPlatform,
        r: &Version,
    ) -> Result<Packages, BinaryPackagesError> {
        let (mut segments, _) = directory(platform, r)?;
        segments.push("PACKAGES".into());
        let mut url = self.base_url.clone();
        url.path_segments_mut()
            .expect("validated repository URL")
            .extend(segments);
        Ok(self.packages_at(client, url).await?)
    }
}
