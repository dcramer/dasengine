//! Optional one-time cached deep star catalogue (HYG v4.1 + ESA Gaia DR4 / DR3).
//!
//! By default (`opt_in_download = false`), the server never touches the network and
//! [`StarCache::open_or_fetch`] returns `Ok(None)` when no local cache exists so the
//! game runs cleanly offline using its bundled baseline catalogue.
//!
//! When the user explicitly opts in (`TELESCOPE_FETCH_CATALOGUES=1` or
//! `CacheConfig::opt_in_download = true`) and no cached tile pack exists yet, the
//! server downloads HYG v4.1 and ESA Gaia DR4 (with automatic fallback to Gaia DR3 if
//! `gaiadr4.gaia_source` is unavailable on the TAP endpoint), deduplicates bright HYG
//! vs. faint Gaia stars, and writes a deterministic quantized binary tile pack
//! (`TSKY0001`) plus `manifest.txt` atomically to disk. Subsequent boots load directly
//! from disk with zero network traffic.

use das_math::{Vec3, cos, sin, sin_cos};
use std::collections::BTreeMap;
use std::f32::consts::PI as PI_F32;
use std::f64::consts::{FRAC_PI_2 as FRAC_PI_2_F64, PI as PI_F64, TAU as TAU_F64};
use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

/// Binary header magic for cached deep-sky tile packs.
pub const MAGIC: [u8; 8] = *b"TSKY0001";
/// Binary tile pack format version.
pub const FORMAT_VERSION: u32 = 1;
/// Spatial grid resolution matching `telescope_client`'s equatorial cell key `(c * 50).floor()`.
pub const CELL_SCALE: f32 = 50.0;
/// Filename of the compiled binary tile pack inside the cache directory.
pub const PACK_FILENAME: &str = "deep_sky.tsky";
/// Filename of the human-readable cache manifest inside the cache directory.
pub const MANIFEST_FILENAME: &str = "manifest.txt";
/// Environment variable overriding the star cache directory path.
pub const ENV_CACHE_DIR: &str = "TELESCOPE_STAR_CACHE";
/// Environment variable opting in to one-time online catalogue downloads (`1` or `true`).
pub const ENV_FETCH_CATALOGUES: &str = "TELESCOPE_FETCH_CATALOGUES";
/// Attribution string recorded in the cache manifest.
pub const ATTRIBUTION: &str = "ESA/Gaia/DPAC; HYG Database v4.1 (CC BY-SA 4.0)";

/// Candidate upstream URLs for HYG Database v4.1 (tried in order).
pub const DEFAULT_HYG_URLS: &[&str] = &[
    "https://raw.githubusercontent.com/astronexus/HYG-Database/main/hyg/CURRENT/hygdata_v41.csv.gz",
    "https://raw.githubusercontent.com/astronexus/HYG-Database/main/hyg/CURRENT/hyg_v41.csv.gz",
];
/// Official ESA Gaia Archive synchronous TAP ADQL endpoint.
pub const DEFAULT_GAIA_TAP_URL: &str = "https://gea.esac.esa.int/tap-server/tap/sync";

const HEADER_BYTES: usize = 40;
const DEG_F64: f64 = PI_F64 / 180.0;
const HOUR_TO_RAD_F64: f64 = TAU_F64 / 24.0;
const DEDUP_RADIUS_RAD: f32 = (10.0 / 3600.0) * (PI_F32 / 180.0);
const DEDUP_MAG_BAND: f32 = 1.5;
const DEFAULT_BV: f32 = 0.65;

// 64-bit PackedStar bit layout (8 bytes, sub-arcsecond astrometric precision):
//   bits  0..22 (22 bits): RA  in [0, 2*PI), step 0.309 arcsec (max error 0.155 arcsec)
//   bits 22..43 (21 bits): Dec in [-PI/2, +PI/2], step 0.309 arcsec (max error 0.155 arcsec)
//   bits 43..55 (12 bits): Mag in [-2.0, 18.475], step 0.005 mag
//   bits 55..63 ( 8 bits): B-V in [-0.5, 2.5], step ~0.0118
//   bit  63     ( 1 bit ): Source flag (0 = HYG v4.1, 1 = Gaia DR4/DR3)
const RA_MASK: u64 = (1 << 22) - 1;
const RA_STEPS: f64 = 4_194_304.0;
const DEC_SHIFT: u32 = 22;
const DEC_MASK: u64 = (1 << 21) - 1;
const DEC_MAX_STEP: f64 = 2_097_150.0; // even so -90, 0, +90 deg are exact
const MAG_SHIFT: u32 = 43;
const MAG_MASK: u64 = (1 << 12) - 1;
const MAG_MIN: f32 = -2.0;
const MAG_STEP: f32 = 0.005;
const BV_SHIFT: u32 = 55;
const BV_MASK: u64 = (1 << 8) - 1;
const BV_MIN: f32 = -0.5;
const BV_SPAN: f32 = 3.0;
const GAIA_BIT_SHIFT: u32 = 63;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Bitflags stored in the binary header indicating which catalogues contributed to the pack.
pub mod source_flags {
    pub const HYG_V41: u32 = 1 << 0;
    pub const GAIA_DR4: u32 = 1 << 1;
    pub const GAIA_DR3: u32 = 1 << 2;
}

/// Catalogue data source for a star or cached pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SourceKind {
    HygV41,
    GaiaDr4,
    GaiaDr3,
}

impl SourceKind {
    /// Human-readable release name recorded in `manifest.txt`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::HygV41 => "HYG v4.1",
            Self::GaiaDr4 => "Gaia DR4",
            Self::GaiaDr3 => "Gaia DR3",
        }
    }

    /// Header bitflag corresponding to this source.
    pub fn flag(self) -> u32 {
        match self {
            Self::HygV41 => source_flags::HYG_V41,
            Self::GaiaDr4 => source_flags::GAIA_DR4,
            Self::GaiaDr3 => source_flags::GAIA_DR3,
        }
    }
}

/// ESA Gaia Archive data release targeted by TAP ADQL queries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GaiaRelease {
    Dr4,
    Dr3,
}

impl GaiaRelease {
    /// Fully qualified TAP table name in the ESA Gaia Archive.
    pub fn table_name(self) -> &'static str {
        match self {
            Self::Dr4 => "gaiadr4.gaia_source",
            Self::Dr3 => "gaiadr3.gaia_source",
        }
    }

    /// Release label written to `manifest.txt`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Dr4 => "Gaia DR4",
            Self::Dr3 => "Gaia DR3",
        }
    }

    /// Corresponding [`SourceKind`].
    pub fn source_kind(self) -> SourceKind {
        match self {
            Self::Dr4 => SourceKind::GaiaDr4,
            Self::Dr3 => SourceKind::GaiaDr3,
        }
    }
}

/// Failure returned by a [`Fetcher`] during an optional download.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchError {
    /// The remote TAP server reported that the requested table (e.g. `gaiadr4.gaia_source`)
    /// does not exist, allowing automatic fallback to `gaiadr3.gaia_source`.
    TableNotFound { table: String, detail: String },
    /// A network, HTTP, or subprocess error.
    Transport(String),
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TableNotFound { table, detail } => {
                write!(f, "TAP table `{table}` is unavailable on the server ({detail})")
            }
            Self::Transport(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for FetchError {}

/// Pluggable network fetcher (defaults to [`CurlFetcher`], mockable in offline tests).
pub trait Fetcher {
    /// Download a resource via HTTP GET (used for HYG v4.1 CSV / CSV.gz).
    fn get(&self, url: &str) -> Result<Vec<u8>, FetchError>;

    /// Run a synchronous ESA Gaia TAP ADQL query returning CSV bytes.
    fn query_gaia_tap(&self, endpoint: &str, adql: &str) -> Result<Vec<u8>, FetchError>;
}

/// Default [`Fetcher`] backed by the system `curl` binary (zero extra Rust crates).
#[derive(Clone, Debug)]
pub struct CurlFetcher {
    /// Maximum time in seconds allowed for a single `curl` request.
    pub timeout_secs: u32,
}

impl Default for CurlFetcher {
    fn default() -> Self {
        Self { timeout_secs: 180 }
    }
}

impl Fetcher for CurlFetcher {
    fn get(&self, url: &str) -> Result<Vec<u8>, FetchError> {
        let timeout = self.timeout_secs.to_string();
        let output = Command::new("curl")
            .args([
                "--silent",
                "--show-error",
                "--location",
                "--max-time",
                &timeout,
                "--write-out",
                "\n%{http_code}",
                url,
            ])
            .output()
            .map_err(|err| {
                FetchError::Transport(format!(
                    "Failed to run `curl` to download {url}: {err}. \
                     Install `curl` or unset {ENV_FETCH_CATALOGUES} to run with the offline star catalogue."
                ))
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(FetchError::Transport(format!(
                "`curl` failed while downloading {url} (exit {}): {}. \
                 Check network connectivity or unset {ENV_FETCH_CATALOGUES} to run offline.",
                output.status,
                stderr.trim()
            )));
        }

        let (body, status) = split_curl_http_status(&output.stdout, url)?;
        if !(200..300).contains(&status) {
            let snippet = body_snippet(body);
            return Err(FetchError::Transport(format!(
                "HTTP {status} while downloading {url}: {snippet}. \
                 Retry later or unset {ENV_FETCH_CATALOGUES} to use the offline star catalogue."
            )));
        }
        Ok(body.to_vec())
    }

    fn query_gaia_tap(&self, endpoint: &str, adql: &str) -> Result<Vec<u8>, FetchError> {
        let timeout = self.timeout_secs.to_string();
        let query_arg = format!("QUERY={adql}");
        let output = Command::new("curl")
            .args([
                "--silent",
                "--show-error",
                "--location",
                "--max-time",
                &timeout,
                "--request",
                "POST",
                "--data-urlencode",
                "REQUEST=doQuery",
                "--data-urlencode",
                "LANG=ADQL",
                "--data-urlencode",
                "FORMAT=csv",
                "--data-urlencode",
                &query_arg,
                "--write-out",
                "\n%{http_code}",
                endpoint,
            ])
            .output()
            .map_err(|err| {
                FetchError::Transport(format!(
                    "Failed to run `curl` to query ESA Gaia TAP at {endpoint}: {err}. \
                     Install `curl` or unset {ENV_FETCH_CATALOGUES} to use the offline star catalogue."
                ))
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(FetchError::Transport(format!(
                "`curl` failed querying ESA Gaia TAP at {endpoint} (exit {}): {}. \
                 Check network connectivity or unset {ENV_FETCH_CATALOGUES} to run offline.",
                output.status,
                stderr.trim()
            )));
        }

        let (body, status) = split_curl_http_status(&output.stdout, endpoint)?;
        let requested_table = extract_from_table(adql).unwrap_or("gaia_source");
        if is_tap_table_not_found(status, body, requested_table) {
            return Err(FetchError::TableNotFound {
                table: requested_table.to_owned(),
                detail: format!("HTTP {status}: {}", body_snippet(body)),
            });
        }
        if !(200..300).contains(&status) || is_votable_error(body) {
            return Err(FetchError::Transport(format!(
                "ESA Gaia TAP query to {endpoint} failed (HTTP {status}): {}. \
                 Retry later or unset {ENV_FETCH_CATALOGUES} to use the offline star catalogue.",
                body_snippet(body)
            )));
        }
        Ok(body.to_vec())
    }
}

/// Configuration for the optional on-disk deep star catalogue cache.
#[derive(Clone, Debug)]
pub struct CacheConfig {
    /// Directory where `deep_sky.tsky` and `manifest.txt` are stored.
    pub cache_dir: PathBuf,
    /// When `false` (the default), missing cache files NEVER trigger network requests.
    pub opt_in_download: bool,
    /// Faintest visual/G magnitude to retain (up to `18.0`).
    pub max_mag: f32,
    /// Minimum declination in degrees to retain (`-50.0` covers Boulder's full horizon; `-90.0` is all-sky).
    pub min_dec_deg: f32,
    /// Magnitude cutoff below/at which HYG v4.1 is authoritative (`<= 8.5`) and above which Gaia is used.
    pub hyg_cutoff_mag: f32,
    /// Optional `TOP N` row cap for Gaia TAP queries so live downloads stay bounded.
    pub gaia_row_limit: Option<u32>,
    /// Ordered HYG v4.1 CSV / CSV.gz download URLs.
    pub hyg_urls: Vec<String>,
    /// ESA Gaia Archive synchronous TAP endpoint URL.
    pub gaia_tap_url: String,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self::from_env_with(|key| std::env::var(key).ok())
    }
}

impl CacheConfig {
    /// Resolve cache location and opt-in download flag from the process environment.
    pub fn from_env() -> Self {
        Self::from_env_with(|key| std::env::var(key).ok())
    }

    /// Deterministic environment resolver suitable for unit tests without mutating env vars.
    pub fn from_env_with<F>(lookup: F) -> Self
    where
        F: Fn(&str) -> Option<String>,
    {
        let non_empty = |key: &str| lookup(key).map(|v| v.trim().to_owned()).filter(|v| !v.is_empty());

        let cache_dir = if let Some(explicit) = non_empty(ENV_CACHE_DIR) {
            PathBuf::from(explicit)
        } else if let Some(xdg) = non_empty("XDG_CACHE_HOME") {
            PathBuf::from(xdg).join("telescope-simulator").join("catalogues")
        } else if let Some(home) = non_empty("HOME") {
            PathBuf::from(home).join(".cache").join("telescope-simulator").join("catalogues")
        } else {
            PathBuf::from(".cache").join("telescope-simulator").join("catalogues")
        };

        let opt_in_download = non_empty(ENV_FETCH_CATALOGUES)
            .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("yes"));

        Self {
            cache_dir,
            opt_in_download,
            max_mag: 16.0,
            min_dec_deg: -50.0,
            hyg_cutoff_mag: 8.5,
            gaia_row_limit: Some(250_000),
            hyg_urls: DEFAULT_HYG_URLS.iter().map(|&u| u.to_owned()).collect(),
            gaia_tap_url: DEFAULT_GAIA_TAP_URL.to_owned(),
        }
    }

    /// Path to the binary tile pack (`<cache_dir>/deep_sky.tsky`).
    pub fn pack_path(&self) -> PathBuf {
        self.cache_dir.join(PACK_FILENAME)
    }

    /// Path to the text manifest (`<cache_dir>/manifest.txt`).
    pub fn manifest_path(&self) -> PathBuf {
        self.cache_dir.join(MANIFEST_FILENAME)
    }
}

/// Human-readable metadata recorded alongside the binary tile pack in `manifest.txt`.
#[derive(Clone, Debug, PartialEq)]
pub struct CacheManifest {
    pub format: String,
    pub hyg_release: String,
    pub gaia_release: String,
    pub star_count: u32,
    pub hyg_star_count: u32,
    pub gaia_star_count: u32,
    pub max_mag: f32,
    pub min_dec_deg: f32,
    pub hyg_cutoff_mag: f32,
    pub attribution: String,
}

impl CacheManifest {
    /// Serialize the manifest to deterministic `key=value` lines.
    pub fn to_text(&self) -> String {
        format!(
            "format={}\n\
             hyg_release={}\n\
             gaia_release={}\n\
             star_count={}\n\
             hyg_star_count={}\n\
             gaia_star_count={}\n\
             max_mag={:.3}\n\
             min_dec_deg={:.3}\n\
             hyg_cutoff_mag={:.3}\n\
             attribution={}\n",
            self.format,
            self.hyg_release,
            self.gaia_release,
            self.star_count,
            self.hyg_star_count,
            self.gaia_star_count,
            self.max_mag,
            self.min_dec_deg,
            self.hyg_cutoff_mag,
            self.attribution,
        )
    }

    /// Parse a `manifest.txt` file written by [`Self::to_text`].
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut kv = BTreeMap::new();
        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                return Err(format!(
                    "Malformed manifest line `{line}` (expected `key=value`). \
                     Delete `{MANIFEST_FILENAME}` and regenerate the cache with {ENV_FETCH_CATALOGUES}=1."
                ));
            };
            kv.insert(k.trim(), v.trim());
        }

        let need = |key: &str| -> Result<String, String> {
            kv.get(key).map(|&v| v.to_owned()).ok_or_else(|| {
                format!(
                    "Manifest is missing required field `{key}`. \
                     Delete `{MANIFEST_FILENAME}` and `{PACK_FILENAME}`, then re-run with {ENV_FETCH_CATALOGUES}=1."
                )
            })
        };
        let parse_u32 = |key: &str| -> Result<u32, String> {
            let s = need(key)?;
            s.parse::<u32>().map_err(|e| {
                format!(
                    "Manifest field `{key}={s}` is not a valid integer ({e}). \
                     Delete `{MANIFEST_FILENAME}` and regenerate the cache."
                )
            })
        };
        let parse_f32 = |key: &str| -> Result<f32, String> {
            let s = need(key)?;
            s.parse::<f32>().map_err(|e| {
                format!(
                    "Manifest field `{key}={s}` is not a valid number ({e}). \
                     Delete `{MANIFEST_FILENAME}` and regenerate the cache."
                )
            })
        };

        Ok(Self {
            format: need("format")?,
            hyg_release: need("hyg_release")?,
            gaia_release: need("gaia_release")?,
            star_count: parse_u32("star_count")?,
            hyg_star_count: parse_u32("hyg_star_count")?,
            gaia_star_count: parse_u32("gaia_star_count")?,
            max_mag: parse_f32("max_mag")?,
            min_dec_deg: parse_f32("min_dec_deg")?,
            hyg_cutoff_mag: parse_f32("hyg_cutoff_mag")?,
            attribution: need("attribution")?,
        })
    }
}

/// Compact 8-byte quantized deep-sky star record with `< 0.25 arcsec` astrometric accuracy
/// and magnitude coverage from `-2.0` down to `18.475`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PackedStar(pub u64);

impl PackedStar {
    /// Quantize J2000 equatorial coordinates (`ra_rad`, `dec_rad`), magnitude, and B-V color index.
    pub fn pack(ra_rad: f64, dec_rad: f64, mag: f32, bv: f32, is_gaia: bool) -> Self {
        let ra_norm = ra_rad.rem_euclid(TAU_F64) / TAU_F64;
        let ra_q = ((ra_norm * RA_STEPS).round() as u64) & RA_MASK;

        let dec_clamped = dec_rad.clamp(-FRAC_PI_2_F64, FRAC_PI_2_F64);
        let dec_norm = (dec_clamped + FRAC_PI_2_F64) / PI_F64;
        let dec_q = (dec_norm * DEC_MAX_STEP).round().clamp(0.0, DEC_MAX_STEP) as u64;

        let mag_q = ((mag - MAG_MIN) / MAG_STEP).round().clamp(0.0, MAG_MASK as f32) as u64;
        let bv_q = (((bv.clamp(-0.5, 2.5) - BV_MIN) / BV_SPAN) * 255.0).round().clamp(0.0, 255.0) as u64;
        let src_bit = u64::from(is_gaia) << GAIA_BIT_SHIFT;

        Self(ra_q | (dec_q << DEC_SHIFT) | (mag_q << MAG_SHIFT) | (bv_q << BV_SHIFT) | src_bit)
    }

    /// Quantized magnitude bucket (`0..=4095`), useful for deterministic brightest-first sorting.
    fn mag_q(self) -> u16 {
        ((self.0 >> MAG_SHIFT) & MAG_MASK) as u16
    }

    /// Unpacked J2000 right ascension in radians (`[0, 2*PI)`).
    pub fn ra_rad(self) -> f32 {
        (((self.0 & RA_MASK) as f64) * (TAU_F64 / RA_STEPS)) as f32
    }

    /// Unpacked J2000 declination in radians (`[-PI/2, +PI/2]`).
    pub fn dec_rad(self) -> f32 {
        ((((self.0 >> DEC_SHIFT) & DEC_MASK) as f64 / DEC_MAX_STEP) * PI_F64 - FRAC_PI_2_F64) as f32
    }

    /// Unit vector in the J2000 equatorial frame matching `telescope_shared::sky::equatorial`.
    pub fn equatorial(self) -> Vec3 {
        equatorial_dir(self.ra_rad(), self.dec_rad())
    }

    /// Unpacked visual / Gaia G magnitude.
    pub fn mag(self) -> f32 {
        MAG_MIN + ((self.0 >> MAG_SHIFT) & MAG_MASK) as f32 * MAG_STEP
    }

    /// Unpacked Johnson B-V color index in `[-0.5, 2.5]`.
    pub fn bv(self) -> f32 {
        BV_MIN + ((self.0 >> BV_SHIFT) & BV_MASK) as f32 * (BV_SPAN / 255.0)
    }

    /// `true` if this star came from Gaia DR4/DR3, `false` if from HYG v4.1.
    pub fn is_gaia(self) -> bool {
        (self.0 >> GAIA_BIT_SHIFT) != 0
    }

    /// Encode to 8 little-endian bytes.
    pub fn to_le_bytes(self) -> [u8; 8] {
        self.0.to_le_bytes()
    }

    /// Decode from 8 little-endian bytes.
    pub fn from_le_bytes(bytes: [u8; 8]) -> Self {
        Self(u64::from_le_bytes(bytes))
    }
}

/// Optional catalogue designations preserved for bright HYG stars.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct StarMetadata {
    pub proper: Option<String>,
    pub bayer_flamsteed: Option<String>,
    pub hip: Option<u32>,
    pub hd: Option<u32>,
}

impl StarMetadata {
    fn is_empty(&self) -> bool {
        self.proper.is_none() && self.bayer_flamsteed.is_none() && self.hip.is_none() && self.hd.is_none()
    }
}

/// Unpacked star returned by [`StarCache::query_cone`].
#[derive(Clone, Debug, PartialEq)]
pub struct CachedStar {
    pub eq: Vec3,
    pub ra_rad: f32,
    pub dec_rad: f32,
    pub mag: f32,
    pub bv: f32,
    pub source: SourceKind,
    pub proper: Option<String>,
    pub bayer_flamsteed: Option<String>,
    pub hip: Option<u32>,
    pub hd: Option<u32>,
}

/// Loaded deterministic spatial deep-sky star cache (`TSKY0001`).
#[derive(Clone, Debug)]
pub struct StarCache {
    source_flags: u32,
    star_count: usize,
    max_mag: f32,
    min_dec_deg: f32,
    cells: BTreeMap<[i32; 3], Vec<PackedStar>>,
    cell_offsets: BTreeMap<[i32; 3], u32>,
    metadata: BTreeMap<u32, StarMetadata>,
    manifest: Option<CacheManifest>,
}

impl StarCache {
    /// Open an existing cached tile pack, or (only if `config.opt_in_download` is `true`)
    /// fetch HYG v4.1 + Gaia DR4/DR3 once via `curl` and compile it atomically to disk.
    ///
    /// Returns `Ok(None)` when the cache does not exist and downloading is disabled.
    pub fn open_or_fetch(config: &CacheConfig) -> Result<Option<Self>, String> {
        Self::open_or_fetch_with(config, &CurlFetcher::default())
    }

    /// Same as [`Self::open_or_fetch`], using an injected [`Fetcher`] (for deterministic tests).
    pub fn open_or_fetch_with<F: Fetcher>(config: &CacheConfig, fetcher: &F) -> Result<Option<Self>, String> {
        let pack_path = config.pack_path();
        let manifest_path = config.manifest_path();

        if pack_path.exists() {
            let loaded =
                Self::load_from_file(&pack_path, manifest_path.exists().then_some(manifest_path.as_path()))?;
            return Ok(Some(loaded));
        }

        if !config.opt_in_download {
            return Ok(None);
        }

        validate_config(config)?;

        let hyg_csv = fetch_hyg_csv(config, fetcher)?;
        let (gaia_release, gaia_csv) = fetch_gaia_csv(config, fetcher)?;

        let hyg_stars =
            parse_hyg_csv(&hyg_csv, config.hyg_cutoff_mag.min(config.max_mag), config.min_dec_deg)?;
        let gaia_stars =
            parse_gaia_csv(&gaia_csv, config.hyg_cutoff_mag, config.max_mag, config.min_dec_deg)?;

        let (cache, manifest) = build_cache(config, gaia_release, hyg_stars, gaia_stars)?;
        let binary = cache.encode_binary();
        let manifest_text = manifest.to_text();

        write_atomic(&pack_path, &binary)?;
        write_atomic(&manifest_path, manifest_text.as_bytes())?;

        Ok(Some(StarCache { manifest: Some(manifest), ..cache }))
    }

    /// Load and validate a compiled `TSKY0001` binary tile pack from disk.
    pub fn load_from_file(path: &Path, manifest_path: Option<&Path>) -> Result<Self, String> {
        let bytes = fs::read(path).map_err(|err| {
            format!(
                "Failed to read cached star pack `{}`: {err}. \
                 Check file permissions or delete `{}` and re-run with {ENV_FETCH_CATALOGUES}=1 to regenerate it.",
                path.display(),
                path.display()
            )
        })?;
        let mut cache = Self::decode_binary(&bytes, path)?;
        if let Some(mpath) = manifest_path
            && let Ok(text) = fs::read_to_string(mpath)
        {
            cache.manifest = Some(
                CacheManifest::parse(&text)
                    .map_err(|err| format!("Corrupt star cache manifest `{}`: {err}", mpath.display()))?,
            );
        }
        Ok(cache)
    }

    /// Bitmask of [`source_flags`] present in this pack.
    pub fn source_flags(&self) -> u32 {
        self.source_flags
    }

    /// Which Gaia data release (`Dr4` or `Dr3`) is cached in this pack, if any.
    pub fn gaia_release(&self) -> Option<GaiaRelease> {
        if self.source_flags & source_flags::GAIA_DR4 != 0 {
            Some(GaiaRelease::Dr4)
        } else if self.source_flags & source_flags::GAIA_DR3 != 0 {
            Some(GaiaRelease::Dr3)
        } else {
            None
        }
    }

    /// Total number of stars in the cached pack.
    pub fn star_count(&self) -> usize {
        self.star_count
    }

    /// Number of populated spatial cells in the cached pack.
    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }

    /// Faintest magnitude limit stored in the binary header.
    pub fn max_mag(&self) -> f32 {
        self.max_mag
    }

    /// Minimum declination limit (degrees) stored in the binary header.
    pub fn min_dec_deg(&self) -> f32 {
        self.min_dec_deg
    }

    /// Parsed `manifest.txt` metadata, if present alongside the binary pack.
    pub fn manifest(&self) -> Option<&CacheManifest> {
        self.manifest.as_ref()
    }

    /// Deterministic spatial cell map keyed by `[ix, iy, iz]`.
    pub fn cells(&self) -> &BTreeMap<[i32; 3], Vec<PackedStar>> {
        &self.cells
    }

    /// Deterministic cone query in J2000 equatorial unit-vector space.
    ///
    /// Returns stars within `radius_rad` of `dir` with `mag <= faintest_mag`,
    /// sorted brightest-first with a total deterministic tie-break on `(ra, dec, bv)`.
    pub fn query_cone(&self, dir: Vec3, radius_rad: f32, faintest_mag: f32) -> Vec<CachedStar> {
        let Some(center) = dir.direction() else {
            return Vec::new();
        };
        if !radius_rad.is_finite() || radius_rad < 0.0 || !faintest_mag.is_finite() {
            return Vec::new();
        }

        let r = radius_rad.clamp(0.0, PI_F32);
        let max_chord = 2.0 * sin(r * 0.5);
        let max_chord_sq = max_chord * max_chord;
        let ([min_x, min_y, min_z], [max_x, max_y, max_z]) = cone_cell_bounds(center, r);

        let aabb_volume =
            i64::from(max_x - min_x + 1) * i64::from(max_y - min_y + 1) * i64::from(max_z - min_z + 1);

        let gaia_source = self.gaia_release().map_or(SourceKind::GaiaDr4, GaiaRelease::source_kind);
        let mut results = Vec::new();

        let mut scan_cell = |key: [i32; 3], stars: &[PackedStar]| {
            let base_idx = self.cell_offsets.get(&key).copied().unwrap_or(0);
            for (local_idx, &packed) in stars.iter().enumerate() {
                let mag = packed.mag();
                if mag > faintest_mag {
                    // Cells are sorted brightest-first.
                    break;
                }
                let eq = packed.equatorial();
                if (eq - center).length_squared() <= max_chord_sq {
                    let is_gaia = packed.is_gaia();
                    let source = if is_gaia { gaia_source } else { SourceKind::HygV41 };
                    let meta =
                        if !is_gaia { self.metadata.get(&(base_idx + local_idx as u32)) } else { None };
                    results.push(CachedStar {
                        eq,
                        ra_rad: packed.ra_rad(),
                        dec_rad: packed.dec_rad(),
                        mag,
                        bv: packed.bv(),
                        source,
                        proper: meta.and_then(|m| m.proper.clone()),
                        bayer_flamsteed: meta.and_then(|m| m.bayer_flamsteed.clone()),
                        hip: meta.and_then(|m| m.hip),
                        hd: meta.and_then(|m| m.hd),
                    });
                }
            }
        };

        if aabb_volume <= 512 {
            for ix in min_x..=max_x {
                for iy in min_y..=max_y {
                    for iz in min_z..=max_z {
                        let key = [ix, iy, iz];
                        if let Some(stars) = self.cells.get(&key) {
                            scan_cell(key, stars);
                        }
                    }
                }
            }
        } else {
            for (&key, stars) in self.cells.range([min_x, min_y, min_z]..=[max_x, max_y, max_z]) {
                if key[1] < min_y || key[1] > max_y || key[2] < min_z || key[2] > max_z {
                    continue;
                }
                scan_cell(key, stars);
            }
        }

        results.sort_by(|a, b| {
            a.mag
                .total_cmp(&b.mag)
                .then_with(|| a.ra_rad.total_cmp(&b.ra_rad))
                .then_with(|| a.dec_rad.total_cmp(&b.dec_rad))
                .then_with(|| a.bv.total_cmp(&b.bv))
        });
        results
    }

    fn encode_binary(&self) -> Vec<u8> {
        let mut payload = Vec::with_capacity(self.cells.len() * 16 + self.star_count * 8);

        for (&[ix, iy, iz], stars) in &self.cells {
            payload.extend_from_slice(&ix.to_le_bytes());
            payload.extend_from_slice(&iy.to_le_bytes());
            payload.extend_from_slice(&iz.to_le_bytes());
            payload.extend_from_slice(&(stars.len() as u32).to_le_bytes());
            for &star in stars {
                payload.extend_from_slice(&star.to_le_bytes());
            }
        }

        for (&star_index, meta) in &self.metadata {
            payload.extend_from_slice(&star_index.to_le_bytes());
            payload.extend_from_slice(&meta.hip.unwrap_or(0).to_le_bytes());
            payload.extend_from_slice(&meta.hd.unwrap_or(0).to_le_bytes());
            let proper_bytes = meta.proper.as_deref().unwrap_or("").as_bytes();
            let proper_len = proper_bytes.len().min(u16::MAX as usize);
            payload.extend_from_slice(&(proper_len as u16).to_le_bytes());
            payload.extend_from_slice(&proper_bytes[..proper_len]);
            let bf_bytes = meta.bayer_flamsteed.as_deref().unwrap_or("").as_bytes();
            let bf_len = bf_bytes.len().min(u16::MAX as usize);
            payload.extend_from_slice(&(bf_len as u16).to_le_bytes());
            payload.extend_from_slice(&bf_bytes[..bf_len]);
        }

        let checksum = fnv1a_32(&payload);
        let mut out = Vec::with_capacity(HEADER_BYTES + payload.len());
        out.extend_from_slice(&MAGIC);
        out.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
        out.extend_from_slice(&self.source_flags.to_le_bytes());
        out.extend_from_slice(&(self.star_count as u32).to_le_bytes());
        out.extend_from_slice(&(self.cells.len() as u32).to_le_bytes());
        out.extend_from_slice(&(self.metadata.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.max_mag.to_bits().to_le_bytes());
        out.extend_from_slice(&self.min_dec_deg.to_bits().to_le_bytes());
        out.extend_from_slice(&checksum.to_le_bytes());
        out.extend_from_slice(&payload);
        out
    }

    fn decode_binary(bytes: &[u8], path: &Path) -> Result<Self, String> {
        let corrupt = |reason: &str| {
            format!(
                "Corrupt star cache file `{}`: {reason}. \
                 Delete `{}` and re-run with {ENV_FETCH_CATALOGUES}=1 to regenerate it \
                 (or run without {ENV_FETCH_CATALOGUES} to use the bundled offline catalogue).",
                path.display(),
                path.display()
            )
        };

        if bytes.len() < HEADER_BYTES {
            return Err(corrupt(&format!(
                "file is truncated ({} bytes, expected at least {HEADER_BYTES}-byte header)",
                bytes.len()
            )));
        }
        if bytes[0..8] != MAGIC {
            return Err(corrupt("invalid header magic (expected `TSKY0001`)"));
        }

        let version = read_u32_le(&bytes[8..12]);
        if version != FORMAT_VERSION {
            return Err(corrupt(&format!(
                "unsupported format version {version} (expected {FORMAT_VERSION})"
            )));
        }

        let source_flags = read_u32_le(&bytes[12..16]);
        let expected_stars = read_u32_le(&bytes[16..20]) as usize;
        let cell_count = read_u32_le(&bytes[20..24]) as usize;
        let metadata_count = read_u32_le(&bytes[24..28]) as usize;
        let max_mag = f32::from_bits(read_u32_le(&bytes[28..32]));
        let min_dec_deg = f32::from_bits(read_u32_le(&bytes[32..36]));
        let expected_checksum = read_u32_le(&bytes[36..40]);

        let payload = &bytes[HEADER_BYTES..];
        let actual_checksum = fnv1a_32(payload);
        if actual_checksum != expected_checksum {
            return Err(corrupt(&format!(
                "checksum mismatch (expected 0x{expected_checksum:08x}, got 0x{actual_checksum:08x})"
            )));
        }

        let mut cursor = 0usize;
        let mut cells = BTreeMap::new();
        let mut cell_offsets = BTreeMap::new();
        let mut prev_key: Option<[i32; 3]> = None;
        let mut total_stars = 0usize;

        for _ in 0..cell_count {
            if cursor + 16 > payload.len() {
                return Err(corrupt("unexpected end of file while reading cell header"));
            }
            let key = [
                read_i32_le(&payload[cursor..cursor + 4]),
                read_i32_le(&payload[cursor + 4..cursor + 8]),
                read_i32_le(&payload[cursor + 8..cursor + 12]),
            ];
            let count = read_u32_le(&payload[cursor + 12..cursor + 16]) as usize;
            cursor += 16;

            if let Some(prev) = prev_key
                && key <= prev
            {
                return Err(corrupt("spatial cell keys are not strictly sorted"));
            }
            if count == 0 {
                return Err(corrupt("encountered empty spatial cell"));
            }
            let star_bytes = count.checked_mul(8).ok_or_else(|| corrupt("cell star count overflow"))?;
            if cursor + star_bytes > payload.len() {
                return Err(corrupt("unexpected end of file while reading cell stars"));
            }

            let mut stars = Vec::with_capacity(count);
            for _ in 0..count {
                let mut raw = [0u8; 8];
                raw.copy_from_slice(&payload[cursor..cursor + 8]);
                cursor += 8;
                stars.push(PackedStar::from_le_bytes(raw));
            }
            cell_offsets.insert(key, total_stars as u32);
            total_stars += count;
            cells.insert(key, stars);
            prev_key = Some(key);
        }

        if total_stars != expected_stars {
            return Err(corrupt(&format!(
                "header star count ({expected_stars}) does not match decoded stars ({total_stars})"
            )));
        }

        let mut metadata = BTreeMap::new();
        let mut prev_meta_idx: Option<u32> = None;
        for _ in 0..metadata_count {
            if cursor + 14 > payload.len() {
                return Err(corrupt("unexpected end of file while reading star metadata header"));
            }
            let star_index = read_u32_le(&payload[cursor..cursor + 4]);
            let hip_raw = read_u32_le(&payload[cursor + 4..cursor + 8]);
            let hd_raw = read_u32_le(&payload[cursor + 8..cursor + 12]);
            let proper_len = u16::from_le_bytes([payload[cursor + 12], payload[cursor + 13]]) as usize;
            cursor += 14;

            if star_index as usize >= total_stars {
                return Err(corrupt("star metadata index out of bounds"));
            }
            if let Some(prev) = prev_meta_idx
                && star_index <= prev
            {
                return Err(corrupt("star metadata entries are not strictly sorted"));
            }
            if cursor + proper_len + 2 > payload.len() {
                return Err(corrupt("unexpected end of file while reading proper name"));
            }
            let proper_str = std::str::from_utf8(&payload[cursor..cursor + proper_len])
                .map_err(|_| corrupt("invalid UTF-8 in star proper name"))?;
            cursor += proper_len;

            let bf_len = u16::from_le_bytes([payload[cursor], payload[cursor + 1]]) as usize;
            cursor += 2;
            if cursor + bf_len > payload.len() {
                return Err(corrupt("unexpected end of file while reading Bayer/Flamsteed designation"));
            }
            let bf_str = std::str::from_utf8(&payload[cursor..cursor + bf_len])
                .map_err(|_| corrupt("invalid UTF-8 in Bayer/Flamsteed designation"))?;
            cursor += bf_len;

            metadata.insert(
                star_index,
                StarMetadata {
                    proper: (!proper_str.is_empty()).then(|| proper_str.to_owned()),
                    bayer_flamsteed: (!bf_str.is_empty()).then(|| bf_str.to_owned()),
                    hip: (hip_raw != 0).then_some(hip_raw),
                    hd: (hd_raw != 0).then_some(hd_raw),
                },
            );
            prev_meta_idx = Some(star_index);
        }

        if cursor != payload.len() {
            return Err(corrupt(&format!(
                "unexpected trailing data ({} extra bytes)",
                payload.len() - cursor
            )));
        }

        Ok(Self {
            source_flags,
            star_count: total_stars,
            max_mag,
            min_dec_deg,
            cells,
            cell_offsets,
            metadata,
            manifest: None,
        })
    }
}

/// Convert Gaia `BP - RP` color index to approximate Johnson `B - V` clamped to `[-0.5, 2.5]`.
pub fn gaia_bp_rp_to_bv(bp_rp: f32) -> f32 {
    if !bp_rp.is_finite() {
        return DEFAULT_BV;
    }
    (0.72 * bp_rp - 0.14).clamp(-0.5, 2.5)
}

/// Deterministic spatial cell key matching `telescope_client`'s equatorial catalogue grid.
pub fn cell_key(eq: Vec3) -> [i32; 3] {
    [
        (eq.x * CELL_SCALE).floor() as i32,
        (eq.y * CELL_SCALE).floor() as i32,
        (eq.z * CELL_SCALE).floor() as i32,
    ]
}

/// Build a valid ESA Gaia TAP ADQL declination-band query for `gaiadr4.gaia_source` or `gaiadr3.gaia_source`.
pub fn build_gaia_band_adql(
    release: GaiaRelease,
    min_mag: f32,
    max_mag: f32,
    min_dec_deg: f32,
    row_limit: Option<u32>,
) -> String {
    let top = row_limit.map_or_else(String::new, |n| format!("TOP {n} "));
    format!(
        "SELECT {top}ra, dec, phot_g_mean_mag, bp_rp, parallax \
         FROM {} \
         WHERE phot_g_mean_mag > {min_mag:.3} AND phot_g_mean_mag <= {max_mag:.3} AND dec >= {min_dec_deg:.3} \
         ORDER BY phot_g_mean_mag ASC",
        release.table_name()
    )
}

/// Build a valid ESA Gaia TAP ADQL cone query for `gaiadr4.gaia_source` or `gaiadr3.gaia_source`.
pub fn build_gaia_cone_adql(
    release: GaiaRelease,
    ra_deg: f64,
    dec_deg: f64,
    radius_deg: f64,
    max_mag: f32,
    row_limit: Option<u32>,
) -> String {
    let top = row_limit.map_or_else(String::new, |n| format!("TOP {n} "));
    format!(
        "SELECT {top}ra, dec, phot_g_mean_mag, bp_rp, parallax \
         FROM {} \
         WHERE 1 = CONTAINS(POINT('ICRS', ra, dec), CIRCLE('ICRS', {ra_deg:.6}, {dec_deg:.6}, {radius_deg:.6})) \
         AND phot_g_mean_mag <= {max_mag:.3} \
         ORDER BY phot_g_mean_mag ASC",
        release.table_name()
    )
}

#[derive(Clone, Debug)]
struct ParsedStar {
    packed: PackedStar,
    eq: Vec3,
    mag: f32,
    metadata: Option<StarMetadata>,
}

fn validate_config(config: &CacheConfig) -> Result<(), String> {
    if !config.max_mag.is_finite() || config.max_mag < -2.0 || config.max_mag > 18.0 {
        return Err(format!(
            "Invalid star cache max_mag `{}`: must be finite and within [-2.0, 18.0]. \
             Adjust CacheConfig::max_mag to a valid magnitude limit.",
            config.max_mag
        ));
    }
    if !config.min_dec_deg.is_finite() || config.min_dec_deg < -90.0 || config.min_dec_deg > 90.0 {
        return Err(format!(
            "Invalid star cache min_dec_deg `{}`: must be finite and within [-90.0, 90.0]. \
             Adjust CacheConfig::min_dec_deg to a valid declination in degrees.",
            config.min_dec_deg
        ));
    }
    if !config.hyg_cutoff_mag.is_finite() || config.hyg_cutoff_mag < -2.0 || config.hyg_cutoff_mag > 18.0 {
        return Err(format!(
            "Invalid star cache hyg_cutoff_mag `{}`: must be finite and within [-2.0, 18.0]. \
             Adjust CacheConfig::hyg_cutoff_mag (default 8.5).",
            config.hyg_cutoff_mag
        ));
    }
    Ok(())
}

fn fetch_hyg_csv<F: Fetcher>(config: &CacheConfig, fetcher: &F) -> Result<String, String> {
    if config.hyg_urls.is_empty() {
        return Err(format!(
            "No HYG v4.1 download URLs are configured. \
             Populate CacheConfig::hyg_urls or unset {ENV_FETCH_CATALOGUES} to run offline."
        ));
    }

    let mut errors = Vec::new();
    for url in &config.hyg_urls {
        match fetcher.get(url) {
            Ok(bytes) => {
                let raw = maybe_gunzip(&bytes, url)?;
                return String::from_utf8(raw).map_err(|err| {
                    format!(
                        "Downloaded HYG v4.1 catalogue from {url} is not valid UTF-8 ({err}). \
                         Retry the download or unset {ENV_FETCH_CATALOGUES} to run offline."
                    )
                });
            }
            Err(err) => errors.push(format!("{url}: {err}")),
        }
    }

    Err(format!(
        "Failed to download HYG v4.1 catalogue from all candidate URLs ({}). \
         Check network connectivity or unset {ENV_FETCH_CATALOGUES} to use the offline catalogue.",
        errors.join("; ")
    ))
}

fn fetch_gaia_csv<F: Fetcher>(config: &CacheConfig, fetcher: &F) -> Result<(GaiaRelease, String), String> {
    if config.max_mag <= config.hyg_cutoff_mag {
        return Ok((GaiaRelease::Dr4, String::from("ra,dec,phot_g_mean_mag,bp_rp,parallax\n")));
    }

    let dr4_adql = build_gaia_band_adql(
        GaiaRelease::Dr4,
        config.hyg_cutoff_mag,
        config.max_mag,
        config.min_dec_deg,
        config.gaia_row_limit,
    );

    match fetcher.query_gaia_tap(&config.gaia_tap_url, &dr4_adql) {
        Ok(bytes) => {
            let text = String::from_utf8(bytes).map_err(|err| {
                format!(
                    "ESA Gaia DR4 TAP response is not valid UTF-8 ({err}). \
                     Retry later or unset {ENV_FETCH_CATALOGUES} to run offline."
                )
            })?;
            Ok((GaiaRelease::Dr4, text))
        }
        Err(FetchError::TableNotFound { .. }) => {
            // Automatic graceful fallback to Gaia DR3 when `gaiadr4.gaia_source` is not yet
            // published on the TAP endpoint or when hitting a DR3 mirror.
            let dr3_adql = build_gaia_band_adql(
                GaiaRelease::Dr3,
                config.hyg_cutoff_mag,
                config.max_mag,
                config.min_dec_deg,
                config.gaia_row_limit,
            );
            let bytes = fetcher.query_gaia_tap(&config.gaia_tap_url, &dr3_adql).map_err(|err| {
                format!(
                    "ESA Gaia DR4 table `{}` was unavailable and fallback query to `{}` also failed: {err}. \
                     Retry later or unset {ENV_FETCH_CATALOGUES} to run offline.",
                    GaiaRelease::Dr4.table_name(),
                    GaiaRelease::Dr3.table_name()
                )
            })?;
            let text = String::from_utf8(bytes).map_err(|err| {
                format!(
                    "ESA Gaia DR3 TAP response is not valid UTF-8 ({err}). \
                     Retry later or unset {ENV_FETCH_CATALOGUES} to run offline."
                )
            })?;
            Ok((GaiaRelease::Dr3, text))
        }
        Err(err) => Err(format!(
            "Failed to query ESA Gaia DR4 TAP at {}: {err}. \
             Check network connectivity or unset {ENV_FETCH_CATALOGUES} to use the offline catalogue.",
            config.gaia_tap_url
        )),
    }
}

fn parse_hyg_csv(csv: &str, max_mag: f32, min_dec_deg: f32) -> Result<Vec<ParsedStar>, String> {
    let mut lines = csv.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    let Some(header_line) = lines.next() else {
        return Err("HYG v4.1 CSV is empty (missing header row). \
             Verify the HYG source URL or re-run with a valid HYG v4.1 CSV."
            .to_owned());
    };

    let cols = header_index_map(header_line);
    let idx_ra = require_col(&cols, "ra", "HYG v4.1")?;
    let idx_dec = require_col(&cols, "dec", "HYG v4.1")?;
    let idx_mag = require_col(&cols, "mag", "HYG v4.1")?;
    let idx_ci = cols.get("ci").copied();
    let idx_proper = cols.get("proper").copied();
    let idx_bf = cols.get("bf").copied();
    let idx_bayer = cols.get("bayer").copied();
    let idx_flam = cols.get("flam").copied();
    let idx_con = cols.get("con").copied();
    let idx_hip = cols.get("hip").copied();
    let idx_hd = cols.get("hd").copied();

    let mut out = Vec::new();
    for line in lines {
        let fields = parse_csv_line(line);
        let Some(ra_hours) = parse_f64_field(&fields, idx_ra) else { continue };
        let Some(dec_deg) = parse_f64_field(&fields, idx_dec) else { continue };
        let Some(mag) = parse_f32_field(&fields, idx_mag) else { continue };

        // Exclude the Sun (Sol, mag -26.7) and anything outside requested bounds.
        if mag < -5.0 || mag > max_mag || (dec_deg as f32) < min_dec_deg {
            continue;
        }
        let proper = idx_proper.and_then(|i| non_empty_field(&fields, i));
        if proper.as_deref().is_some_and(|p| p.eq_ignore_ascii_case("Sol")) {
            continue;
        }

        let bayer_flamsteed = idx_bf.and_then(|i| non_empty_field(&fields, i)).or_else(|| {
            let bayer = idx_bayer.and_then(|i| non_empty_field(&fields, i)).unwrap_or_default();
            let flam = idx_flam.and_then(|i| non_empty_field(&fields, i)).unwrap_or_default();
            let con = idx_con.and_then(|i| non_empty_field(&fields, i))?;
            if bayer.is_empty() && flam.is_empty() {
                None
            } else {
                Some(format!("{flam}{bayer} {con}").trim().to_owned())
            }
        });

        let hip = idx_hip.and_then(|i| parse_u32_field(&fields, i)).filter(|&v| v > 0);
        let hd = idx_hd.and_then(|i| parse_u32_field(&fields, i)).filter(|&v| v > 0);
        let bv = idx_ci.and_then(|i| parse_f32_field(&fields, i)).map_or(DEFAULT_BV, |v| v.clamp(-0.5, 2.5));

        let ra_rad = ra_hours * HOUR_TO_RAD_F64;
        let dec_rad = dec_deg * DEG_F64;
        let packed = PackedStar::pack(ra_rad, dec_rad, mag, bv, false);
        let meta = StarMetadata { proper, bayer_flamsteed, hip, hd };

        out.push(ParsedStar {
            eq: packed.equatorial(),
            mag: packed.mag(),
            packed,
            metadata: (!meta.is_empty()).then_some(meta),
        });
    }

    Ok(out)
}

fn parse_gaia_csv(
    csv: &str,
    min_mag: f32,
    max_mag: f32,
    min_dec_deg: f32,
) -> Result<Vec<ParsedStar>, String> {
    let mut lines = csv.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    let Some(header_line) = lines.next() else {
        return Err("ESA Gaia TAP CSV is empty (missing header row). \
             Verify the Gaia TAP endpoint or retry the download."
            .to_owned());
    };

    let cols = header_index_map(header_line);
    let idx_ra = require_col(&cols, "ra", "ESA Gaia")?;
    let idx_dec = require_col(&cols, "dec", "ESA Gaia")?;
    let idx_mag = require_col(&cols, "phot_g_mean_mag", "ESA Gaia")?;
    let idx_bp_rp = cols.get("bp_rp").copied();
    let idx_parallax = cols.get("parallax").copied();

    let mut out = Vec::new();
    for line in lines {
        let fields = parse_csv_line(line);
        let Some(ra_deg) = parse_f64_field(&fields, idx_ra) else { continue };
        let Some(dec_deg) = parse_f64_field(&fields, idx_dec) else { continue };
        let Some(mag) = parse_f32_field(&fields, idx_mag) else { continue };
        if let Some(p_idx) = idx_parallax
            && let Some(raw) = fields.get(p_idx)
            && !raw.trim().is_empty()
            && raw.trim().parse::<f32>().is_err()
        {
            continue;
        }

        if mag <= min_mag || mag > max_mag || (dec_deg as f32) < min_dec_deg {
            continue;
        }

        let bv = idx_bp_rp.and_then(|i| parse_f32_field(&fields, i)).map_or(DEFAULT_BV, gaia_bp_rp_to_bv);

        let ra_rad = ra_deg * DEG_F64;
        let dec_rad = dec_deg * DEG_F64;
        let packed = PackedStar::pack(ra_rad, dec_rad, mag, bv, true);

        out.push(ParsedStar { eq: packed.equatorial(), mag: packed.mag(), packed, metadata: None });
    }

    Ok(out)
}

fn build_cache(
    config: &CacheConfig,
    gaia_release: GaiaRelease,
    hyg_stars: Vec<ParsedStar>,
    gaia_stars: Vec<ParsedStar>,
) -> Result<(StarCache, CacheManifest), String> {
    let mut hyg_spatial: BTreeMap<[i32; 3], Vec<Vec3>> = BTreeMap::new();
    let mut raw_cells: BTreeMap<[i32; 3], Vec<(PackedStar, Option<StarMetadata>)>> = BTreeMap::new();

    let mut hyg_count = 0u32;
    for star in hyg_stars {
        let key = cell_key(star.eq);
        hyg_spatial.entry(key).or_default().push(star.eq);
        raw_cells.entry(key).or_default().push((star.packed, star.metadata));
        hyg_count = hyg_count.saturating_add(1);
    }

    // Deduplicate Gaia stars near the HYG/Gaia magnitude boundary if an HYG star already
    // occupies the same sky position within 10 arcsec.
    let dedup_chord = 2.0 * sin(DEDUP_RADIUS_RAD * 0.5);
    let dedup_chord_sq = dedup_chord * dedup_chord;
    let mut gaia_count = 0u32;

    for star in gaia_stars {
        let key = cell_key(star.eq);
        if star.mag <= config.hyg_cutoff_mag + DEDUP_MAG_BAND
            && has_nearby_star(&hyg_spatial, key, star.eq, dedup_chord_sq)
        {
            continue;
        }
        raw_cells.entry(key).or_default().push((star.packed, None));
        gaia_count = gaia_count.saturating_add(1);
    }

    let mut cells = BTreeMap::new();
    let mut cell_offsets = BTreeMap::new();
    let mut metadata = BTreeMap::new();
    let mut star_index = 0u32;

    for (key, mut entries) in raw_cells {
        entries.sort_by(|a, b| {
            a.0.mag_q().cmp(&b.0.mag_q()).then_with(|| a.0.0.cmp(&b.0.0)).then_with(|| a.1.cmp(&b.1))
        });

        cell_offsets.insert(key, star_index);
        let mut packed_vec = Vec::with_capacity(entries.len());
        for (packed, meta) in entries {
            if let Some(m) = meta {
                metadata.insert(star_index, m);
            }
            packed_vec.push(packed);
            star_index = star_index
                .checked_add(1)
                .ok_or_else(|| "Star cache exceeded u32::MAX star capacity".to_owned())?;
        }
        cells.insert(key, packed_vec);
    }

    let mut flags = 0u32;
    if hyg_count > 0 {
        flags |= source_flags::HYG_V41;
    }
    if gaia_count > 0 {
        flags |= gaia_release.source_kind().flag();
    }

    let manifest = CacheManifest {
        format: String::from_utf8_lossy(&MAGIC).into_owned(),
        hyg_release: if hyg_count > 0 { SourceKind::HygV41.as_str().to_owned() } else { "None".to_owned() },
        gaia_release: if gaia_count > 0 { gaia_release.label().to_owned() } else { "None".to_owned() },
        star_count: star_index,
        hyg_star_count: hyg_count,
        gaia_star_count: gaia_count,
        max_mag: config.max_mag,
        min_dec_deg: config.min_dec_deg,
        hyg_cutoff_mag: config.hyg_cutoff_mag,
        attribution: ATTRIBUTION.to_owned(),
    };

    let cache = StarCache {
        source_flags: flags,
        star_count: star_index as usize,
        max_mag: config.max_mag,
        min_dec_deg: config.min_dec_deg,
        cells,
        cell_offsets,
        metadata,
        manifest: None,
    };

    Ok((cache, manifest))
}

fn has_nearby_star(
    spatial: &BTreeMap<[i32; 3], Vec<Vec3>>,
    center_key: [i32; 3],
    eq: Vec3,
    max_chord_sq: f32,
) -> bool {
    for dx in -1..=1 {
        for dy in -1..=1 {
            for dz in -1..=1 {
                let probe = [center_key[0] + dx, center_key[1] + dy, center_key[2] + dz];
                if let Some(points) = spatial.get(&probe)
                    && points.iter().any(|&p| (p - eq).length_squared() <= max_chord_sq)
                {
                    return true;
                }
            }
        }
    }
    false
}

fn equatorial_dir(ra: f32, dec: f32) -> Vec3 {
    let (sd, cd) = sin_cos(dec);
    let (sr, cr) = sin_cos(ra);
    Vec3::new(cd * cr, cd * sr, sd)
}

fn cone_cell_bounds(center: Vec3, radius: f32) -> ([i32; 3], [i32; 3]) {
    let max_cell = CELL_SCALE as i32;
    let min_cell = -max_cell;
    if radius >= PI_F32 - 1e-4 {
        return ([min_cell; 3], [max_cell; 3]);
    }
    let cos_r = cos(radius);
    let sin_r = sin(radius);
    let axis_range = |d: f32| -> (i32, i32) {
        let perp = (1.0 - d * d).max(0.0).sqrt();
        let hi = if d >= cos_r { 1.0 } else { (d * cos_r + sin_r * perp).clamp(-1.0, 1.0) };
        let lo = if -d >= cos_r { -1.0 } else { (d * cos_r - sin_r * perp).clamp(-1.0, 1.0) };
        let lo_cell = (((lo - 1e-4).max(-1.0)) * CELL_SCALE).floor() as i32;
        let hi_cell = (((hi + 1e-4).min(1.0)) * CELL_SCALE).floor() as i32;
        (lo_cell.clamp(min_cell, max_cell), hi_cell.clamp(min_cell, max_cell))
    };
    let (min_x, max_x) = axis_range(center.x);
    let (min_y, max_y) = axis_range(center.y);
    let (min_z, max_z) = axis_range(center.z);
    ([min_x, min_y, min_z], [max_x, max_y, max_z])
}

fn write_atomic(target: &Path, bytes: &[u8]) -> Result<(), String> {
    let Some(dir) = target.parent() else {
        return Err(format!(
            "Invalid cache file path `{}` (no parent directory). Set {ENV_CACHE_DIR} to a writable folder.",
            target.display()
        ));
    };
    fs::create_dir_all(dir).map_err(|err| {
        format!(
            "Failed to create star cache directory `{}`: {err}. \
             Check directory permissions or set {ENV_CACHE_DIR} to a writable location.",
            dir.display()
        )
    })?;

    let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let filename = target.file_name().and_then(|n| n.to_str()).unwrap_or("cache");
    let tmp_path = dir.join(format!("{filename}.{pid}.{seq}.tmp"));

    let write_res = (|| -> std::io::Result<()> {
        let mut file = fs::File::create(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!(
            "Failed to write temporary star cache file `{}`: {err}. \
             Check disk space and permissions for `{}`.",
            tmp_path.display(),
            dir.display()
        ));
    }

    if let Err(err) = fs::rename(&tmp_path, target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!(
            "Failed to atomically move `{}` into place at `{}`: {err}. \
             Check filesystem permissions for `{}`.",
            tmp_path.display(),
            target.display(),
            dir.display()
        ));
    }

    Ok(())
}

fn maybe_gunzip(bytes: &[u8], source_url: &str) -> Result<Vec<u8>, String> {
    if bytes.len() < 2 || bytes[0] != 0x1f || bytes[1] != 0x8b {
        return Ok(bytes.to_vec());
    }

    let mut child = Command::new("gzip")
        .args(["-dc"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| {
            format!(
                "Downloaded gzip-compressed HYG catalogue from {source_url}, \
                 but failed to run `gzip -dc`: {err}. Install `gzip` or point CacheConfig::hyg_urls at a plain CSV."
            )
        })?;

    let mut stdin = child.stdin.take();
    let input = bytes.to_vec();
    let writer = std::thread::spawn(move || {
        if let Some(mut s) = stdin.take() {
            let _ = s.write_all(&input);
        }
    });

    let output = child.wait_with_output().map_err(|err| {
        format!(
            "Failed while decompressing HYG catalogue from {source_url} with `gzip -dc`: {err}. \
             Re-download the catalogue or check disk/memory availability."
        )
    })?;
    let _ = writer.join();

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "`gzip -dc` failed to decompress HYG catalogue from {source_url} (exit {}): {}. \
             The download may be corrupt; retry with {ENV_FETCH_CATALOGUES}=1.",
            output.status,
            stderr.trim()
        ));
    }
    Ok(output.stdout)
}

fn split_curl_http_status<'a>(stdout: &'a [u8], url: &str) -> Result<(&'a [u8], u16), FetchError> {
    let trimmed = stdout.strip_suffix(b"\n").unwrap_or(stdout);
    let Some(pos) = trimmed.iter().rposition(|&b| b == b'\n') else {
        let code_str = std::str::from_utf8(trimmed).unwrap_or("").trim();
        let code = code_str.parse::<u16>().map_err(|_| {
            FetchError::Transport(format!(
                "Unexpected `curl` response from {url} (missing HTTP status footer). \
                 Retry later or unset {ENV_FETCH_CATALOGUES} to run offline."
            ))
        })?;
        return Ok((&[], code));
    };
    let code_str = std::str::from_utf8(&trimmed[pos + 1..]).unwrap_or("").trim();
    let code = code_str.parse::<u16>().map_err(|_| {
        FetchError::Transport(format!(
            "Could not parse HTTP status `{code_str}` from `curl` response for {url}. \
             Retry later or unset {ENV_FETCH_CATALOGUES} to run offline."
        ))
    })?;
    Ok((&trimmed[..pos], code))
}

fn extract_from_table(adql: &str) -> Option<&str> {
    let lower = adql.to_ascii_lowercase();
    let idx = lower.find(" from ")?;
    let rest = adql[idx + 6..].trim_start();
    rest.split_whitespace().next()
}

fn is_votable_error(body: &[u8]) -> bool {
    let text = String::from_utf8_lossy(body);
    let lower = text.to_ascii_lowercase();
    lower.contains("query_status") && lower.contains("error")
}

fn is_tap_table_not_found(status: u16, body: &[u8], table: &str) -> bool {
    if status == 404 {
        return true;
    }
    let text = String::from_utf8_lossy(body);
    let lower = text.to_ascii_lowercase();
    let mentions_table =
        lower.contains(&table.to_ascii_lowercase()) || lower.contains("gaiadr4") || lower.contains("table");
    let unknown_phrase = lower.contains("unknown table")
        || lower.contains("table not found")
        || lower.contains("does not exist")
        || lower.contains("cannot resolve")
        || lower.contains("unresolved")
        || lower.contains("not found in tap_schema")
        || lower.contains("invalid table")
        || lower.contains("no such table");
    (status == 400 || is_votable_error(body)) && mentions_table && unknown_phrase
}

fn body_snippet(body: &[u8]) -> String {
    let text = String::from_utf8_lossy(body);
    let trimmed = text.trim();
    if trimmed.len() <= 200 { trimmed.to_owned() } else { format!("{}...", &trimmed[..200]) }
}

fn header_index_map(header_line: &str) -> BTreeMap<String, usize> {
    let clean_header = header_line.trim_start_matches('\u{feff}');
    parse_csv_line(clean_header)
        .into_iter()
        .enumerate()
        .map(|(idx, name)| (name.trim().to_ascii_lowercase(), idx))
        .collect()
}

fn require_col(cols: &BTreeMap<String, usize>, name: &str, source_label: &str) -> Result<usize, String> {
    cols.get(name).copied().ok_or_else(|| {
        format!(
            "{source_label} CSV header is missing required column `{name}`. \
             Check that the upstream {source_label} URL returns a valid CSV table."
        )
    })
}

fn parse_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars().peekable();
    let mut in_quotes = false;

    while let Some(c) = chars.next() {
        match c {
            '"' if in_quotes => {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    current.push('"');
                } else {
                    in_quotes = false;
                }
            }
            '"' if current.is_empty() => {
                in_quotes = true;
            }
            ',' if !in_quotes => {
                fields.push(std::mem::take(&mut current));
            }
            _ => current.push(c),
        }
    }
    fields.push(current);
    fields
}

fn non_empty_field(fields: &[String], idx: usize) -> Option<String> {
    fields.get(idx).map(|s| s.trim()).filter(|s| !s.is_empty()).map(str::to_owned)
}

fn parse_f64_field(fields: &[String], idx: usize) -> Option<f64> {
    let v = fields.get(idx)?.trim().parse::<f64>().ok()?;
    v.is_finite().then_some(v)
}

fn parse_f32_field(fields: &[String], idx: usize) -> Option<f32> {
    let v = fields.get(idx)?.trim().parse::<f32>().ok()?;
    v.is_finite().then_some(v)
}

fn parse_u32_field(fields: &[String], idx: usize) -> Option<u32> {
    let raw = fields.get(idx)?.trim();
    if raw.is_empty() {
        return None;
    }
    raw.parse::<u32>().ok().or_else(|| {
        // Some CSV exports format integer IDs like "32349.0".
        let f = raw.parse::<f64>().ok()?;
        (f.is_finite() && f >= 0.0 && f <= f64::from(u32::MAX) && f.fract() == 0.0).then_some(f as u32)
    })
}

fn read_u32_le(bytes: &[u8]) -> u32 {
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn read_i32_le(bytes: &[u8]) -> i32 {
    i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn fnv1a_32(data: &[u8]) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for &b in data {
        hash ^= u32::from(b);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}
