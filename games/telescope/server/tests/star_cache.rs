#[path = "../src/star_cache.rs"]
mod star_cache;

use das_math::{Vec3, asin, sin_cos};
use star_cache::{
    ATTRIBUTION, CacheConfig, CacheManifest, CurlFetcher, ENV_CACHE_DIR, ENV_FETCH_CATALOGUES,
    FORMAT_VERSION, FetchError, Fetcher, GaiaRelease, MAGIC, MANIFEST_FILENAME, PACK_FILENAME, PackedStar,
    SourceKind, StarCache, build_gaia_band_adql, build_gaia_cone_adql, cell_key, gaia_bp_rp_to_bv,
    source_flags,
};
use std::f32::consts::PI;
use std::f64::consts::PI as PI_F64;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

const DEG_F32: f32 = PI / 180.0;
const ARCSEC_PER_RAD: f32 = (180.0 / PI) * 3600.0;

static TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(0);

struct TempCacheDir {
    path: PathBuf,
}

impl TempCacheDir {
    fn new(tag: &str) -> Self {
        let seq = TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("telescope_star_cache_test_{tag}_{pid}_{seq}"));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temp test cache dir");
        Self { path }
    }

    fn config(&self, opt_in_download: bool) -> CacheConfig {
        CacheConfig {
            cache_dir: self.path.clone(),
            opt_in_download,
            max_mag: 18.0,
            min_dec_deg: -90.0,
            hyg_cutoff_mag: 8.5,
            gaia_row_limit: Some(50_000),
            ..CacheConfig::from_env_with(|_| None)
        }
    }
}

impl Drop for TempCacheDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn sample_hyg_csv() -> String {
    // Realistic HYG v4.1 rows (RA in hours, Dec in degrees):
    // - Sol (must be excluded!)
    // - Sirius (RA 6.752481h, Dec -16.716116 deg, Vmag -1.46, B-V 0.009)
    // - Vega (RA 18.615649h, Dec +38.783689 deg, Vmag 0.03, B-V 0.000)
    // - Polaris (RA 2.530301h, Dec +89.264109 deg, Vmag 1.97, B-V 0.636)
    // - Boundary star at mag 8.40 near Vega (RA 18.620000h, Dec +38.800000 deg) for dedup testing
    // - Faint HYG star at mag 10.20 (must be excluded since > hyg_cutoff_mag 8.5)
    [
        "id,hip,hd,bf,proper,ra,dec,mag,ci,bayer,flam,con",
        "0,,,\"\",Sol,0.000000,0.000000,-26.70,0.656,,,",
        "32263,32349,48915,\"9Alp CMa\",Sirius,6.752481,-16.716116,-1.46,0.009,Alp,9,CMa",
        "91262,91262,172167,\"3Alp Lyr\",Vega,18.615649,38.783689,0.03,0.000,Alp,3,Lyr",
        "11767,11767,8890,\"1Alp UMi\",Polaris,2.530301,89.264109,1.97,0.636,Alp,1,UMi",
        "91500,91500,172999,,\"Boundary Lyr\",18.620000,38.800000,8.40,0.95,Gam,14,Lyr",
        "99999,99999,199999,,\"Faint HYG\",18.630000,38.810000,10.20,1.10,,,",
    ]
    .join("\n")
}

fn sample_gaia_csv() -> String {
    // Realistic ESA Gaia DR4 / DR3 TAP CSV rows (RA in degrees, Dec in degrees):
    // - Bright Gaia star (mag 5.0 -> excluded because <= 8.5 HYG cutoff)
    // - Boundary duplicate of "Boundary Lyr" (RA = 18.62h * 15 = 279.3000 deg, Dec = 38.8000 deg, mag 8.65 -> deduplicated!)
    // - Distinct Gaia star 1 near Vega (RA 279.250000 deg, Dec 38.790000 deg, mag 11.45, bp_rp 1.20)
    // - Deep faint Gaia star 2 near Vega (RA 279.260000 deg, Dec 38.780000 deg, mag 15.80, bp_rp 0.45)
    // - Ultra-faint Gaia star 3 near Vega (RA 279.240000 deg, Dec 38.770000 deg, mag 17.50, bp_rp 2.10)
    // - Faint Gaia star near Sirius (RA 101.290000 deg, Dec -16.720000 deg, mag 14.25, bp_rp empty -> default B-V)
    [
        "ra,dec,phot_g_mean_mag,bp_rp,parallax",
        "279.234735,38.783689,5.00,0.02,130.23",
        "279.300100,38.800100,8.65,1.40,3.10",
        "279.250000,38.790000,11.45,1.20,1.85",
        "279.260000,38.780000,15.80,0.45,0.42",
        "279.240000,38.770000,17.50,2.10,0.18",
        "101.290000,-16.720000,14.25,,0.77",
    ]
    .join("\n")
}

struct MockFetcher {
    hyg_bytes: Vec<u8>,
    gaia_bytes: Vec<u8>,
    dr4_missing: bool,
    fail_first_hyg_url: bool,
    get_calls: AtomicUsize,
    tap_calls: AtomicUsize,
    recorded_adql: Mutex<Vec<String>>,
}

impl MockFetcher {
    fn dr4_ok() -> Self {
        Self {
            hyg_bytes: sample_hyg_csv().into_bytes(),
            gaia_bytes: sample_gaia_csv().into_bytes(),
            dr4_missing: false,
            fail_first_hyg_url: false,
            get_calls: AtomicUsize::new(0),
            tap_calls: AtomicUsize::new(0),
            recorded_adql: Mutex::new(Vec::new()),
        }
    }

    fn total_calls(&self) -> usize {
        self.get_calls.load(Ordering::SeqCst) + self.tap_calls.load(Ordering::SeqCst)
    }
}

impl Fetcher for MockFetcher {
    fn get(&self, url: &str) -> Result<Vec<u8>, FetchError> {
        let call = self.get_calls.fetch_add(1, Ordering::SeqCst);
        if self.fail_first_hyg_url && call == 0 {
            return Err(FetchError::Transport(format!("HTTP 404 for {url}")));
        }
        Ok(self.hyg_bytes.clone())
    }

    fn query_gaia_tap(&self, _endpoint: &str, adql: &str) -> Result<Vec<u8>, FetchError> {
        self.tap_calls.fetch_add(1, Ordering::SeqCst);
        self.recorded_adql.lock().unwrap().push(adql.to_owned());
        if self.dr4_missing && adql.contains("gaiadr4.gaia_source") {
            return Err(FetchError::TableNotFound {
                table: "gaiadr4.gaia_source".to_owned(),
                detail: "HTTP 400: Unknown table gaiadr4.gaia_source in TAP_SCHEMA".to_owned(),
            });
        }
        Ok(self.gaia_bytes.clone())
    }
}

fn equatorial_vec(ra_deg: f32, dec_deg: f32) -> Vec3 {
    let (sd, cd) = sin_cos(dec_deg * DEG_F32);
    let (sr, cr) = sin_cos(ra_deg * DEG_F32);
    Vec3::new(cd * cr, cd * sr, sd)
}

fn angular_separation_arcsec(a: Vec3, b: Vec3) -> f32 {
    let half_chord = ((a - b).length() * 0.5).clamp(0.0, 1.0);
    2.0 * asin(half_chord) * ARCSEC_PER_RAD
}

#[test]
fn offline_disabled_mode_returns_none_with_zero_network_calls() {
    let dir = TempCacheDir::new("offline");
    let config = dir.config(false);
    let fetcher = MockFetcher::dr4_ok();

    let result = StarCache::open_or_fetch_with(&config, &fetcher).expect("offline boot must not fail");
    assert!(result.is_none(), "missing cache with opt_in_download=false must return Ok(None)");
    assert_eq!(fetcher.total_calls(), 0, "offline mode must make zero network calls");
    assert!(!config.pack_path().exists(), "offline mode must not create pack file");
    assert!(!config.manifest_path().exists(), "offline mode must not create manifest file");

    // Also verify default CurlFetcher path does not touch the network when disabled.
    let via_default = StarCache::open_or_fetch(&config).expect("default offline open_or_fetch");
    assert!(via_default.is_none());
}

#[test]
fn mock_fetch_compiles_atomically_and_second_call_hits_disk_cache() {
    let dir = TempCacheDir::new("one_time");
    let config = dir.config(true);
    let fetcher = MockFetcher::dr4_ok();

    // First call: fetches HYG + Gaia DR4 once and compiles atomically to disk.
    let cache1 = StarCache::open_or_fetch_with(&config, &fetcher)
        .expect("initial fetch should succeed")
        .expect("opt-in fetch must return Some(StarCache)");

    assert_eq!(fetcher.get_calls.load(Ordering::SeqCst), 1);
    assert_eq!(fetcher.tap_calls.load(Ordering::SeqCst), 1);
    assert_eq!(cache1.gaia_release(), Some(GaiaRelease::Dr4));
    assert_eq!(cache1.source_flags(), source_flags::HYG_V41 | source_flags::GAIA_DR4);
    // 4 HYG stars (Sirius, Vega, Polaris, Boundary Lyr; Sol & mag 10.2 excluded)
    // + 4 Gaia stars (mag 5.0 excluded, boundary dup skipped) = 8 total.
    assert_eq!(cache1.star_count(), 8);
    assert!(cache1.cell_count() > 0);
    assert_eq!(cache1.max_mag(), 18.0);
    assert_eq!(cache1.min_dec_deg(), -90.0);

    // Verify no lingering .tmp files remain after atomic rename.
    let entries: Vec<String> = fs::read_dir(&dir.path)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(entries.iter().any(|n| n == PACK_FILENAME));
    assert!(entries.iter().any(|n| n == MANIFEST_FILENAME));
    assert!(
        !entries.iter().any(|n| n.ends_with(".tmp")),
        "atomic write must not leave .tmp files behind: {entries:?}"
    );

    // Inspect manifest.txt directly on disk.
    let manifest_text = fs::read_to_string(config.manifest_path()).expect("read manifest.txt");
    let parsed_manifest = CacheManifest::parse(&manifest_text).expect("parse manifest.txt");
    assert_eq!(parsed_manifest.format, String::from_utf8_lossy(&MAGIC));
    assert_eq!(parsed_manifest.hyg_release, "HYG v4.1");
    assert_eq!(parsed_manifest.gaia_release, "Gaia DR4");
    assert_eq!(parsed_manifest.star_count, 8);
    assert_eq!(parsed_manifest.hyg_star_count, 4);
    assert_eq!(parsed_manifest.gaia_star_count, 4);
    assert_eq!(parsed_manifest.attribution, ATTRIBUTION);
    assert!(manifest_text.contains("ESA/Gaia/DPAC"));
    assert!(manifest_text.contains("HYG Database v4.1"));
    assert_eq!(cache1.manifest(), Some(&parsed_manifest));

    // Second call with opt_in_download = true: MUST hit disk cache with ZERO fetcher calls!
    let fetcher2 = MockFetcher::dr4_ok();
    let cache2 = StarCache::open_or_fetch_with(&config, &fetcher2)
        .expect("cached load should succeed")
        .expect("existing cache must return Some(StarCache)");
    assert_eq!(fetcher2.total_calls(), 0, "second call must never re-download");
    assert_eq!(cache2.star_count(), cache1.star_count());
    assert_eq!(cache2.cells(), cache1.cells());
    assert_eq!(cache2.manifest(), Some(&parsed_manifest));

    // Third call with opt_in_download = false: still loads the existing cache from disk!
    let offline_cfg = dir.config(false);
    let cache3 = StarCache::open_or_fetch_with(&offline_cfg, &fetcher2)
        .expect("offline load of existing cache")
        .expect("existing cache should load even when opt_in_download=false");
    assert_eq!(fetcher2.total_calls(), 0);
    assert_eq!(cache3.star_count(), 8);
}

#[test]
fn gaia_dr4_table_not_found_falls_back_to_gaia_dr3_and_records_manifest() {
    let dir = TempCacheDir::new("dr3_fallback");
    let config = dir.config(true);
    let mut fetcher = MockFetcher::dr4_ok();
    fetcher.dr4_missing = true;

    let cache = StarCache::open_or_fetch_with(&config, &fetcher)
        .expect("DR4 -> DR3 fallback should succeed")
        .expect("fallback should produce a cache");

    // Verify TAP was queried twice: first gaiadr4.gaia_source, then gaiadr3.gaia_source.
    let queries = fetcher.recorded_adql.lock().unwrap();
    assert_eq!(queries.len(), 2);
    assert!(queries[0].contains("gaiadr4.gaia_source"), "first query must target DR4: {}", queries[0]);
    assert!(queries[1].contains("gaiadr3.gaia_source"), "second query must fall back to DR3: {}", queries[1]);

    // Verify binary flags and manifest record Gaia DR3.
    assert_eq!(cache.gaia_release(), Some(GaiaRelease::Dr3));
    assert_eq!(cache.source_flags(), source_flags::HYG_V41 | source_flags::GAIA_DR3);
    let manifest_text = fs::read_to_string(config.manifest_path()).expect("read manifest.txt");
    assert!(manifest_text.contains("gaia_release=Gaia DR3"), "manifest:\n{manifest_text}");

    // Reload from disk and verify Gaia stars report SourceKind::GaiaDr3.
    let reloaded = StarCache::load_from_file(&config.pack_path(), Some(&config.manifest_path()))
        .expect("reload DR3 pack");
    let vega_dir = equatorial_vec(18.615649 * 15.0, 38.783689);
    let stars = reloaded.query_cone(vega_dir, 0.5 * DEG_F32, 18.0);
    assert!(stars.iter().any(|s| s.source == SourceKind::GaiaDr3));
    assert!(!stars.iter().any(|s| s.source == SourceKind::GaiaDr4));
}

#[test]
fn bright_hyg_and_faint_gaia_round_trip_with_sub_arcsec_accuracy_and_deterministic_cone_query() {
    let dir = TempCacheDir::new("accuracy");
    let config = dir.config(true);
    let fetcher = MockFetcher::dr4_ok();

    let _ = StarCache::open_or_fetch_with(&config, &fetcher).unwrap().unwrap();
    let cache = StarCache::load_from_file(&config.pack_path(), Some(&config.manifest_path()))
        .expect("reload compiled pack from disk");

    // 1. Query Vega field (0.2 deg radius, down to mag 18.0):
    //    Should return Vega (HYG, 0.03), Boundary Lyr (HYG, 8.40, deduped against Gaia 8.65),
    //    and 3 faint Gaia DR4 stars (11.45, 15.80, 17.50) in strict brightest-first order!
    let vega_expected_eq = equatorial_vec(18.615649 * 15.0, 38.783689);
    let vega_field = cache.query_cone(vega_expected_eq, 0.2 * DEG_F32, 18.0);
    assert_eq!(vega_field.len(), 5, "expected Vega + Boundary Lyr + 3 Gaia stars, got {vega_field:#?}");

    // Verify deterministic brightest-first ordering across repeated calls.
    let vega_field_repeat = cache.query_cone(vega_expected_eq, 0.2 * DEG_F32, 18.0);
    assert_eq!(vega_field, vega_field_repeat);
    for pair in vega_field.windows(2) {
        assert!(pair[0].mag <= pair[1].mag, "cone results must be sorted brightest-first");
    }

    // Check Vega (bright HYG star with full metadata + sub-arcsec accuracy).
    let vega = &vega_field[0];
    assert_eq!(vega.source, SourceKind::HygV41);
    assert_eq!(vega.proper.as_deref(), Some("Vega"));
    assert_eq!(vega.bayer_flamsteed.as_deref(), Some("3Alp Lyr"));
    assert_eq!(vega.hip, Some(91262));
    assert_eq!(vega.hd, Some(172167));
    assert!((vega.mag - 0.03).abs() < 0.01);
    let vega_err_arcsec = angular_separation_arcsec(vega.eq, vega_expected_eq);
    assert!(vega_err_arcsec < 1.0, "Vega positional error {vega_err_arcsec} arcsec must be < 1 arcsec");

    // Check Boundary Lyr (HYG kept, nearby Gaia 8.65 deduplicated, fallback bf synthesized from bayer/flam/con).
    let boundary = &vega_field[1];
    assert_eq!(boundary.source, SourceKind::HygV41);
    assert_eq!(boundary.proper.as_deref(), Some("Boundary Lyr"));
    assert_eq!(boundary.bayer_flamsteed.as_deref(), Some("14Gam Lyr"));
    assert!((boundary.mag - 8.40).abs() < 0.01);

    // Check faintest Gaia DR4 star (mag 17.50, BP-RP 2.10 -> B-V = 0.72*2.10 - 0.14 = 1.372).
    let faintest = &vega_field[4];
    assert_eq!(faintest.source, SourceKind::GaiaDr4);
    assert!((faintest.mag - 17.50).abs() < 0.01);
    let expected_bv = gaia_bp_rp_to_bv(2.10);
    assert!((faintest.bv - expected_bv).abs() < 0.02, "expected bv ~{expected_bv}, got {}", faintest.bv);
    let faint_expected_eq = equatorial_vec(279.24, 38.77);
    let faint_err_arcsec = angular_separation_arcsec(faintest.eq, faint_expected_eq);
    assert!(
        faint_err_arcsec < 1.0,
        "Faint Gaia mag 17.5 positional error {faint_err_arcsec} arcsec must be < 1 arcsec"
    );

    // Magnitude cutoff filtering inside query_cone (mag <= 12.0 excludes 15.80 and 17.50).
    let medium = cache.query_cone(vega_expected_eq, 0.2 * DEG_F32, 12.0);
    assert_eq!(medium.len(), 3);

    // 2. Query Sirius field (southern declination -16.716 deg, negative Vmag -1.46).
    let sirius_expected_eq = equatorial_vec(6.752481 * 15.0, -16.716116);
    let sirius_field = cache.query_cone(sirius_expected_eq, 0.2 * DEG_F32, 18.0);
    assert_eq!(sirius_field.len(), 2, "expected Sirius + 1 faint Gaia star");
    assert_eq!(sirius_field[0].proper.as_deref(), Some("Sirius"));
    assert!((sirius_field[0].mag - (-1.46)).abs() < 0.01);
    assert!(angular_separation_arcsec(sirius_field[0].eq, sirius_expected_eq) < 1.0);
    // Faint Gaia star near Sirius had blank bp_rp -> default B-V 0.65.
    assert!((sirius_field[1].bv - 0.65).abs() < 0.02);

    // 3. Query Polaris near the North Celestial Pole (+89.264 deg) AND wide-angle all-sky query.
    let polaris_expected_eq = equatorial_vec(2.530301 * 15.0, 89.264_11);
    let polaris_field = cache.query_cone(polaris_expected_eq, 1.0 * DEG_F32, 6.0);
    assert_eq!(polaris_field.len(), 1);
    assert_eq!(polaris_field[0].proper.as_deref(), Some("Polaris"));
    assert!(angular_separation_arcsec(polaris_field[0].eq, polaris_expected_eq) < 1.0);

    // Wide cone (whole sky) exercises the BTreeMap::range code path.
    let all_sky = cache.query_cone(Vec3::Z, PI, 18.0);
    assert_eq!(all_sky.len(), 8);
    // Zero/invalid inputs return empty cleanly.
    assert!(cache.query_cone(Vec3::ZERO, 1.0, 18.0).is_empty());
    assert!(cache.query_cone(Vec3::Z, -0.1, 18.0).is_empty());
}

#[test]
fn corrupt_cache_file_returns_clear_actionable_error() {
    let dir = TempCacheDir::new("corrupt");
    let config = dir.config(true);
    let fetcher = MockFetcher::dr4_ok();

    // First generate a valid pack on disk.
    let _ = StarCache::open_or_fetch_with(&config, &fetcher).unwrap().unwrap();
    let pack_path = config.pack_path();
    let valid_bytes = fs::read(&pack_path).expect("read valid pack");
    let path_str = pack_path.display().to_string();

    // Case A: Bad magic bytes.
    fs::write(&pack_path, b"BADMAGIC1234567890123456789012345678901234567890").unwrap();
    let err_magic = StarCache::open_or_fetch_with(&config, &fetcher).unwrap_err();
    assert!(err_magic.contains(&path_str), "error must name file path: {err_magic}");
    assert!(
        err_magic.contains("Delete") && err_magic.contains(ENV_FETCH_CATALOGUES),
        "must be actionable: {err_magic}"
    );
    assert!(err_magic.contains("magic"), "must explain cause: {err_magic}");

    // Case B: Truncated file.
    fs::write(&pack_path, &valid_bytes[..12]).unwrap();
    let err_trunc = StarCache::open_or_fetch_with(&config, &fetcher).unwrap_err();
    assert!(err_trunc.contains(&path_str), "error must name file path: {err_trunc}");
    assert!(err_trunc.contains("truncated"), "must explain truncation: {err_trunc}");

    // Case C: Flipped bit in payload (caught by FNV-1a checksum).
    let mut flipped = valid_bytes.clone();
    let last = flipped.len() - 1;
    flipped[last] ^= 0x55;
    fs::write(&pack_path, &flipped).unwrap();
    let err_cksum = StarCache::open_or_fetch_with(&config, &fetcher).unwrap_err();
    assert!(err_cksum.contains(&path_str), "error must name file path: {err_cksum}");
    assert!(err_cksum.contains("checksum"), "must explain checksum mismatch: {err_cksum}");
    assert!(err_cksum.contains("Delete"), "must tell user how to fix: {err_cksum}");

    // Case D: Unsupported format version.
    let mut bad_ver = valid_bytes;
    bad_ver[8..12].copy_from_slice(&(FORMAT_VERSION + 99).to_le_bytes());
    fs::write(&pack_path, &bad_ver).unwrap();
    let err_ver = StarCache::open_or_fetch_with(&config, &fetcher).unwrap_err();
    assert!(err_ver.contains(&path_str), "error must name file path: {err_ver}");
    assert!(err_ver.contains("version"), "must explain version mismatch: {err_ver}");
}

#[test]
fn env_config_adql_helpers_gzip_and_packed_star_boundaries() {
    // 1. Environment resolution priority: TELESCOPE_STAR_CACHE > XDG_CACHE_HOME > HOME.
    let c_explicit = CacheConfig::from_env_with(|k| match k {
        ENV_CACHE_DIR => Some("/custom/stars".to_owned()),
        "XDG_CACHE_HOME" => Some("/xdg".to_owned()),
        "HOME" => Some("/home/astro".to_owned()),
        ENV_FETCH_CATALOGUES => Some("1".to_owned()),
        _ => None,
    });
    assert_eq!(c_explicit.cache_dir, PathBuf::from("/custom/stars"));
    assert!(c_explicit.opt_in_download);

    let c_xdg = CacheConfig::from_env_with(|k| match k {
        "XDG_CACHE_HOME" => Some("/xdg".to_owned()),
        "HOME" => Some("/home/astro".to_owned()),
        _ => None,
    });
    assert_eq!(c_xdg.cache_dir, PathBuf::from("/xdg/telescope-simulator/catalogues"));
    assert!(!c_xdg.opt_in_download);

    let c_home = CacheConfig::from_env_with(|k| (k == "HOME").then(|| "/home/astro".to_owned()));
    assert_eq!(c_home.cache_dir, PathBuf::from("/home/astro/.cache/telescope-simulator/catalogues"));
    assert!(!c_home.opt_in_download);

    // 2. ADQL builders produce valid DR4/DR3 queries.
    let band_dr4 = build_gaia_band_adql(GaiaRelease::Dr4, 8.5, 16.0, -50.0, Some(100_000));
    assert!(band_dr4.contains("SELECT TOP 100000 ra, dec, phot_g_mean_mag, bp_rp, parallax"));
    assert!(band_dr4.contains("FROM gaiadr4.gaia_source"));
    assert!(band_dr4.contains("phot_g_mean_mag <= 16.000"));
    assert!(band_dr4.contains("dec >= -50.000"));

    let cone_dr3 = build_gaia_cone_adql(GaiaRelease::Dr3, 279.234, 38.783, 1.5, 17.0, None);
    assert!(cone_dr3.contains("FROM gaiadr3.gaia_source"));
    assert!(
        cone_dr3
            .contains("CONTAINS(POINT('ICRS', ra, dec), CIRCLE('ICRS', 279.234000, 38.783000, 1.500000))")
    );
    assert!(!cone_dr3.contains("TOP "));

    // 3. Gaia BP-RP -> B-V conversion clamping & NaN safety.
    assert!((gaia_bp_rp_to_bv(1.0) - 0.58).abs() < 1e-5);
    assert_eq!(gaia_bp_rp_to_bv(-5.0), -0.5);
    assert_eq!(gaia_bp_rp_to_bv(10.0), 2.5);
    assert_eq!(gaia_bp_rp_to_bv(f32::NAN), 0.65);

    // 4. PackedStar precision across celestial poles, RA wraparound, and mag 18.0.
    let north_pole = PackedStar::pack(0.0, PI_F64 * 0.5, 18.0, 2.5, true);
    assert!((north_pole.dec_rad() - PI * 0.5).abs() < 1e-6);
    assert!((north_pole.mag() - 18.0).abs() < 0.005);
    assert!((north_pole.bv() - 2.5).abs() < 0.01);
    assert!(north_pole.is_gaia());
    assert_eq!(PackedStar::from_le_bytes(north_pole.to_le_bytes()), north_pole);
    assert!(angular_separation_arcsec(north_pole.equatorial(), Vec3::Z) < 0.25);
    assert_eq!(cell_key(Vec3::Z), [0, 0, 50]);

    let south_pole = PackedStar::pack(PI_F64 * 2.0, -PI_F64 * 0.5, -1.46, -0.5, false);
    assert!(south_pole.ra_rad().abs() < 1e-6);
    assert!((south_pole.dec_rad() + PI * 0.5).abs() < 1e-6);
    assert!(!south_pole.is_gaia());

    // 5. Gzipped HYG CSV + fallback URL recovery.
    let mut gzip_child = Command::new("gzip")
        .args(["-c"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn gzip for test fixture");
    gzip_child.stdin.take().unwrap().write_all(sample_hyg_csv().as_bytes()).unwrap();
    let gz_hyg = gzip_child.wait_with_output().expect("gzip output").stdout;
    assert_eq!(&gz_hyg[0..2], &[0x1f, 0x8b]);

    let dir = TempCacheDir::new("gzip_hyg");
    let config = dir.config(true);
    let mut fetcher = MockFetcher::dr4_ok();
    fetcher.hyg_bytes = gz_hyg;
    fetcher.fail_first_hyg_url = true;

    let cache = StarCache::open_or_fetch_with(&config, &fetcher)
        .expect("gzipped HYG + fallback URL should succeed")
        .expect("should return Some(StarCache)");
    assert_eq!(fetcher.get_calls.load(Ordering::SeqCst), 2, "should retry second HYG URL");
    assert_eq!(cache.star_count(), 8);

    // Exercise default constructors & Display for FetchError / CurlFetcher / SourceKind.
    let _ = CacheConfig::default();
    let _ = CacheConfig::from_env();
    let _ = CurlFetcher::default();
    let err_display =
        FetchError::TableNotFound { table: "gaiadr4.gaia_source".to_owned(), detail: "400".to_owned() }
            .to_string();
    assert!(err_display.contains("gaiadr4.gaia_source"));
    assert_eq!(SourceKind::GaiaDr4.as_str(), "Gaia DR4");
    assert_eq!(SourceKind::GaiaDr3.as_str(), "Gaia DR3");
}
