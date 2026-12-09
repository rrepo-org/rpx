use std::{collections::BTreeMap, fs, io, path::Path, path::PathBuf};

pub const OS_RELEASE_PATHS: [&str; 2] = ["/etc/os-release", "/usr/lib/os-release"];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OsRelease {
    fields: BTreeMap<String, String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ReadError {
    #[error("no os-release file exists at {}", OS_RELEASE_PATHS.join(" or "))]
    NotFound,
    #[error("failed to read {}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

impl OsRelease {
    pub fn read() -> Result<Self, ReadError> {
        Self::read_first(&OS_RELEASE_PATHS)
    }

    pub fn read_first(paths: &[impl AsRef<Path>]) -> Result<Self, ReadError> {
        for path in paths {
            let path = path.as_ref();
            match fs::read_to_string(path) {
                Ok(text) => return Ok(Self::parse(&text)),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(source) => {
                    return Err(ReadError::Io {
                        path: path.to_path_buf(),
                        source,
                    });
                }
            }
        }
        Err(ReadError::NotFound)
    }

    pub fn parse(text: &str) -> Self {
        let fields = text.lines().filter_map(parse_line).collect();
        Self { fields }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.fields.get(key).map(String::as_str)
    }
}

fn parse_line(line: &str) -> Option<(String, String)> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let (key, value) = line.split_once('=')?;
    if !is_variable_name(key) {
        return None;
    }
    Some((key.to_owned(), unquote(value)?))
}

fn is_variable_name(key: &str) -> bool {
    let mut chars = key.chars();
    chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn unquote(value: &str) -> Option<String> {
    if let Some(rest) = value.strip_prefix('\'') {
        return rest.strip_suffix('\'').map(str::to_owned);
    }
    if let Some(rest) = value.strip_prefix('"') {
        let inner = rest.strip_suffix('"')?;
        return Some(unescape(inner, |c| matches!(c, '$' | '`' | '"' | '\\')));
    }
    Some(unescape(value, |_| true))
}

fn unescape(value: &str, escapable: impl Fn(char) -> bool) -> String {
    let mut result = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some(next) if escapable(next) => result.push(next),
                Some(next) => {
                    result.push('\\');
                    result.push(next);
                }
                None => result.push('\\'),
            }
        } else {
            result.push(c);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_unquoted_and_quoted_values() {
        let release = OsRelease::parse(
            "ID=ubuntu\nNAME=\"Ubuntu\"\nVERSION='24.04 LTS'\nVERSION_CODENAME=noble\n",
        );
        assert_eq!(release.get("ID"), Some("ubuntu"));
        assert_eq!(release.get("NAME"), Some("Ubuntu"));
        assert_eq!(release.get("VERSION"), Some("24.04 LTS"));
        assert_eq!(release.get("VERSION_CODENAME"), Some("noble"));
        assert_eq!(release.get("UBUNTU_CODENAME"), None);
    }

    #[test]
    fn skips_comments_blank_lines_and_invalid_assignments() {
        let release = OsRelease::parse(
            "# a comment\n\n   \nnot an assignment\n=empty key\n1ID=digit first\nID=debian\nNAME=\"unterminated\n",
        );
        assert_eq!(release, OsRelease::parse("ID=debian"));
    }

    #[test]
    fn trims_whitespace_around_lines() {
        let release = OsRelease::parse("  ID=debian  \r\n\tVERSION_CODENAME=trixie\r\n");
        assert_eq!(release.get("ID"), Some("debian"));
        assert_eq!(release.get("VERSION_CODENAME"), Some("trixie"));
    }

    #[test]
    fn last_assignment_wins() {
        let release = OsRelease::parse("ID=first\nID=second\n");
        assert_eq!(release.get("ID"), Some("second"));
    }

    #[test]
    fn unescapes_like_a_shell() {
        let release = OsRelease::parse(concat!(
            r#"DOUBLE="say \"hi\" \$HOME \`x\` \\ \n""#,
            "\n",
            r#"SINGLE='keeps \" and \\ as written'"#,
            "\n",
            r"UNQUOTED=a\ b\\c\d",
            "\n",
            r#"TRAILING="ends with \\""#,
            "\n",
        ));
        assert_eq!(release.get("DOUBLE"), Some(r#"say "hi" $HOME `x` \ \n"#));
        assert_eq!(release.get("SINGLE"), Some(r#"keeps \" and \\ as written"#));
        assert_eq!(release.get("UNQUOTED"), Some(r"a b\cd"));
        assert_eq!(release.get("TRAILING"), Some(r"ends with \"));
    }

    #[test]
    fn empty_values_are_kept() {
        let release = OsRelease::parse("VARIANT=\nVARIANT_ID=\"\"\n");
        assert_eq!(release.get("VARIANT"), Some(""));
        assert_eq!(release.get("VARIANT_ID"), Some(""));
    }

    #[test]
    fn reads_the_first_existing_file() {
        let directory = std::env::temp_dir().join(format!(
            "linux-distribution-test-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        fs::create_dir_all(&directory).unwrap();
        let missing = directory.join("missing");
        let fallback = directory.join("os-release");
        fs::write(&fallback, "ID=debian\n").unwrap();

        let release = OsRelease::read_first(&[&missing, &fallback]).unwrap();
        assert_eq!(release.get("ID"), Some("debian"));
        assert!(matches!(
            OsRelease::read_first(&[&missing]),
            Err(ReadError::NotFound)
        ));
        assert!(matches!(
            OsRelease::read_first(&[&directory, &fallback]),
            Err(ReadError::Io { .. })
        ));
        fs::remove_dir_all(&directory).unwrap();
    }
}
