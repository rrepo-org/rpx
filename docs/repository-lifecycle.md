# Repository lifecycle and metadata authority

`PackageRepository` is an enum of shared CRAN, rrepo, Git, and local handles.
Concrete implementations expose native operations; resolution chooses how to
combine indexes, version endpoints, or single-package sources. They do not
construct solver candidates or implement a uniform repository trait.

## Protocol SDKs and client injection

`cran-sdk` and `rrepo-sdk` own endpoint construction, native response models,
parsing, and protocol errors. They borrow a `reqwest_middleware::ClientWithMiddleware`
per call. A plain reqwest client can be converted once; middleware clients retain
their complete chain and request initializers. SDK descriptors own only their URL.

The dependency direction is `rpx -> SDKs -> reqwest/middleware + metadata parsers`.
Neither SDK imports rpx or the other SDK. rpx's HTTP module configures the shared
client, authentication, HTTP tracing/progress, and URL display. Both SDKs own
binary routing from a target and metadata R version, including the R 4.6 ARM64
transition to Sonoma. `cran-sdk` takes a `BinaryPlatform`, which adds Linux as
`bin/linux/<codename>-<arch>/contrib/<x.y>` for Ubuntu and Debian; `rrepo-sdk`
takes a triple and has no Linux route yet. rpx detects the platform once per run,
reading the distribution from os-release, and installs from source when it is
unsupported.
Both SDKs validate/normalize base URLs at construction. The adapters delegate URL
identity to their SDK descriptor, using the same no-trailing-slash convention as
application configuration and lockfile parsing (host-root URLs retain `/`).

The rpx repository adapters retain Moka caches, source identity, and all existing
archive-support and fallback policy. SDK error variants retain native causes and
parse findings; rpx matches native HTTP errors for its availability policy and
provides positioned diagnostics.
The CRAN SDK also exposes the latest web DESCRIPTION endpoint even though rpx's
resolver uses index or version-pinned source metadata instead.

The non-publishable `archive-stream` crate accepts async readers and reads a
selected regular file from a gzip tar stream without filesystem extraction or
whole-archive buffering. CRAN owns HTTP adaptation and DESCRIPTION parsing. It
stops after the selected entry, leaving the archive tail unconsumed/unvalidated.

The non-publishable `directory-listing` crate parses HTML autoindexes with a real
HTML parser and nginx JSON into generic file/directory entries. CRAN selects exact
package archive filenames and parses versions. Unknown HTTP-200 documents and
explicitly truncated listings are reported as errors. HTTP status policy stays
in rpx; the parser owns neither network requests nor R package semantics.

SDK operation spans inherit caller tracing context and cover metadata parsing.
Injected middleware owns HTTP spans; rpx owns terminal UI and streamed-download
progress. SDKs configure no subscriber, runtime, cache, or authentication state.

## Ownership

- Each native adapter owns its `probe` operation, including index-cache
  initialization. CRAN fetches its index and probes archive support concurrently,
  then returns a fully initialized handle. The outer enum only races repository
  types and combines discovery failures. Lockfile reconstruction performs no I/O.
  Repeated HTTP repository URLs in one configuration load share discovery and
  handles while retaining their precedence positions.
- CRAN exposes one metadata lookup, cached by `(package, version)`: matching
  index metadata first, then current source, then archive only after a 404/410.
  Concurrent lookups share the complete search; successful metadata and confirmed
  absence are cached, while request/parsing/identity errors are not. Physical
  source location is not part of the cache key.
- Cloning preserves the shared caches, Git commit cell, and local DESCRIPTION
  overrides. Configuration equality is not metadata snapshot identity.
- Locked replay reconstructs each repository record once and shares it among
  packages. The existing first-matching-URL lockfile semantics are preserved.
- Git configuration validation compares normalized fields without creating caches.
- Local overrides remain authoritative for metadata reads. The same path can have
  different staged descriptions; local sources are not interned by path.

## Fresh resolution versus locked replay

`rpx lock` resolves from current repository metadata. Previous locked versions are
preferences, not hard constraints, and previous locked dependencies never seed
the resolver's metadata state. Editing a version in the lock and running `lock`
therefore refreshes its dependency graph from the actual selected package.

The solver retains validated declared dependencies in strong per-resolution
state keyed by source slot, package name, and version. `PackageVersion` equality
continues to compare versions only for solver ranges; it is not a metadata key.
`ResolvedPackage` carries the selected source/version and dependency relations.
The result is assembled before the provider is dropped, without post-solve
hydration or a dependency on repository-cache retention.

`rpx sync` instead trusts the locked versions and relations after configuration
validation. It constructs package records directly, without synthesizing a
DESCRIPTION or requesting repository metadata. Other commands retain their
existing explicit choice between resolution and valid-lock replay.

Declared Imports/Depends/LinkingTo relations are retained for lockfile output.
The solver filters runtime dependencies when deriving constraints; sync filters
R when building task edges. Root resolution requirements retain their distinct
project policy, including Suggests. Git repository serialization still finalizes
configured commits, including unused configured Git sources as before.

## CRAN candidate discovery

Current PACKAGES membership is a fast path, not a prerequisite for archive
candidates. The resolver uses native directory listings when available. The
legacy `archive_support` field describes listing availability only: it does not
assert that known archive files are absent.

When directory listing is unavailable (including a denied per-package listing),
an eligible preferred version is probed at its current source URL and then its
archive URL. A successful source DESCRIPTION must identify the requested package
and version. The parsed description is shared through Moka with subsequent
dependency queries. Missing probes are also memoized for the current CLI run.

Only HTTP 404/410 from an artifact endpoint means absence. Authentication/access
failures, server failures, bad archives, and mismatched metadata propagate as
errors rather than silently selecting a newer version. An unavailable preferred
version falls back to the normal best eligible candidate; a preference excluded
by the version range is not probed. This discovers known preferred versions, not
an arbitrary history when the server offers no listing.

Source requests for metadata do not populate a new persistent metadata store.
Sync retains its existing artifact cache and binary-first download behavior.
For a CRAN-like repository, the adapter caches each binary `PACKAGES` index like
the source index. A listed `Path`/`File` for the exact version is requested first,
then R's default file name; an unlisted version requests the default name only.

## Compatibility

The lockfile wire format and artifact/installer cache versions are unchanged.
Repository dispatch no longer uses a second registry enum. `RegistryCacheKey` is
an opaque hash-only representation with explicit legacy kind tags, tested against
the previous cache-key encoding. The runtime repository enum is not hashed into
artifact cache keys.

Moka remains per-invocation memoization. Persistent HTTP caching, TTL handling,
and disk-cache garbage collection are deferred.
