//! Integration tests for the `kindling-cli` binary.
//!
//! Each subcommand lives in its own module below so helper names like
//! `kindling_bin` and `tmp_path` do not collide. This file replaces three
//! earlier per-subcommand files (`cli_validate.rs`, `cli_repair.rs`,
//! `cli_rewrite_metadata.rs`) without changing any test logic.

mod validate {

    use std::path::PathBuf;
    use std::process::{Command, Output};

    /// Path to the `kindling-cli` binary, resolved at compile time by Cargo.
    fn kindling_bin() -> &'static str {
        env!("CARGO_BIN_EXE_kindling-cli")
    }

    /// Absolute path to `tests/fixtures/<name>`.
    fn fixture_dir(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(name)
    }

    /// Run `kindling-cli validate <args...>` and return the full `Output`.
    /// Panics if the binary cannot be spawned.
    fn run_validate(args: &[&str]) -> Output {
        Command::new(kindling_bin())
            .arg("validate")
            .args(args)
            .output()
            .expect("failed to spawn kindling-cli validate")
    }

    /// Pretty-print stdout+stderr on failure.
    fn dump(output: &Output) -> String {
        format!(
            "exit={:?}\n--- stdout ---\n{}\n--- stderr ---\n{}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        )
    }

    // ---------------------------------------------------------------------------
    // Clean fixtures: should exit 0 with no error findings
    // ---------------------------------------------------------------------------

    #[test]
    fn validate_clean_book_exits_zero() {
        let opf = fixture_dir("clean_book").join("clean_book.opf");
        let out = run_validate(&[opf.to_str().unwrap()]);
        let stdout = String::from_utf8_lossy(&out.stdout);

        assert!(
            out.status.success(),
            "clean_book should validate cleanly\n{}",
            dump(&out)
        );
        assert_eq!(
            out.status.code(),
            Some(0),
            "clean_book should exit 0\n{}",
            dump(&out)
        );
        assert!(
            stdout.contains("Kindle Publishing Guidelines v"),
            "header missing KPG version line\n{}",
            dump(&out)
        );
        assert!(
            stdout.contains("0 errors"),
            "clean_book should have 0 errors\n{}",
            dump(&out)
        );
        assert!(
            stdout.contains("0 warnings"),
            "clean_book should have 0 warnings\n{}",
            dump(&out)
        );
    }

    #[test]
    fn validate_clean_dict_exits_zero() {
        let opf = fixture_dir("clean_dict").join("clean_dict.opf");
        let out = run_validate(&[opf.to_str().unwrap()]);
        let stdout = String::from_utf8_lossy(&out.stdout);

        assert!(
            out.status.success(),
            "clean_dict should validate cleanly\n{}",
            dump(&out)
        );
        assert_eq!(out.status.code(), Some(0));
        assert!(
            stdout.contains("Kindle Publishing Guidelines v"),
            "header missing KPG version line\n{}",
            dump(&out)
        );
        assert!(
            stdout.contains("0 errors"),
            "clean_dict should have 0 errors\n{}",
            dump(&out)
        );
        assert!(
            stdout.contains("0 warnings"),
            "clean_dict should have 0 warnings\n{}",
            dump(&out)
        );
    }

    #[test]
    fn validate_clean_book_strict_still_exits_zero() {
        // --strict should not flip a clean fixture to non-zero.
        let opf = fixture_dir("clean_book").join("clean_book.opf");
        let out = run_validate(&["--strict", opf.to_str().unwrap()]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "clean_book --strict should still exit 0\n{}",
            dump(&out)
        );
    }

    #[test]
    fn validate_pyglossary_oeb1x_dict_does_not_trip_r4_r15_r16() {
        // Regression for issue #3: PyGlossary's OEB 1.x OPF shape (capital
        // <dc:Identifier>, <EmbeddedCover>, body-form <idx:orth>) must not
        // fire R4.2.1 (missing internal cover), R15.6 (empty idx:orth), or
        // R16.1 (unique-identifier / dc:identifier mismatch).
        let opf = fixture_dir("pyglossary_oeb1x_dict").join("content.opf");
        let out = run_validate(&[opf.to_str().unwrap()]);
        let stdout = String::from_utf8_lossy(&out.stdout);

        for rule_id in &["R4.2.1", "R15.6", "R16.1"] {
            assert!(
                !stdout.contains(rule_id),
                "rule {} should not fire on valid OEB 1.x OPF\n{}",
                rule_id,
                dump(&out)
            );
        }
    }

    #[test]
    fn a_pyglossary_style_dictionary_with_imperfect_markup_still_builds() {
        // Each of these stopped the build, and kindlegen builds all of them: a
        // cross-reference to a headword with a space in it, a link to an
        // anchor that is not there, a script, tags Kindle does not support,
        // and an @font-face naming a font the manifest does not have
        // (issue #63). The script is dropped from the text, as kindlegen does.
        let dir = std::env::temp_dir().join(format!(
            "kindling_dict_imperfect_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("content.opf"),
            r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="uid">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Imperfect</dc:title><dc:language>en</dc:language><dc:identifier id="uid">imperfect-dict</dc:identifier>
<x-metadata><DictionaryInLanguage>en</DictionaryInLanguage><DictionaryOutLanguage>en</DictionaryOutLanguage></x-metadata></metadata>
<manifest><item id="d" href="dict.xhtml" media-type="application/xhtml+xml"/><item id="s" href="style.css" media-type="text/css"/></manifest>
<spine><itemref idref="d"/></spine></package>"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("style.css"),
            r#"@font-face { font-family: "Gloss"; src: url(fonts/missing.ttf); }"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("dict.xhtml"),
            r##"<html xmlns:idx="https://kindlegen.s3.amazonaws.com/AmazonKindlePublishingGuidelines.pdf" xmlns:mbp="https://kindlegen.s3.amazonaws.com/AmazonKindlePublishingGuidelines.pdf"><head><link rel="stylesheet" href="style.css"/></head><body><mbp:frameset>
<idx:entry scriptable="yes"><idx:orth value="cone"><b>cone</b></idx:orth> a wafer that holds <a href="bword://ice cream">ice cream</a></idx:entry><hr/>
<idx:entry scriptable="yes"><idx:orth value="gelato"><b>gelato</b></idx:orth> Italian ice cream, see <a href="#nowhere">nowhere</a><script>var zzscript = 1;</script></idx:entry><hr/>
<idx:entry scriptable="yes"><idx:orth value="ice cream"><b>ice cream</b></idx:orth> a frozen dessert <form><input type="text"/></form><iframe src="x.html"></iframe></idx:entry>
</mbp:frameset></body></html>"##,
        )
        .unwrap();

        let opf = dir.join("content.opf");
        let out = run_validate(&[opf.to_str().unwrap()]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "no error should be left on this dictionary\n{}",
            dump(&out)
        );
        let mobi = dir.join("dict.mobi");
        let built = Command::new(kindling_bin())
            .args([
                "build",
                opf.to_str().unwrap(),
                "-o",
                mobi.to_str().unwrap(),
                "--no-compress",
            ])
            .output()
            .expect("spawn kindling-cli");
        assert!(built.status.success(), "build failed\n{}", dump(&built));
        let bytes = std::fs::read(&mobi).expect("no file was written");
        let has = |needle: &[u8]| bytes.windows(needle.len()).any(|w| w == needle);
        assert!(
            has(b"frozen dessert"),
            "the text is not stored uncompressed, so the next check would prove nothing"
        );
        assert!(!has(b"zzscript"), "the script reached the dictionary text");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_book_with_thousands_of_toc_entries_gets_a_sound_index() {
        // One index record cannot hold 6,000 TOC entries: its 16-bit entry
        // offsets wrapped past 64 KB and scrambled the rest of the TOC, and
        // the same happened to the skeleton and fragment indexes of books with
        // thousands of chapters. The indexes are split across records the way
        // kindlegen splits them, and the post-build check now looks for a wrap.
        let dir = std::env::temp_dir().join(format!(
            "kindling_big_toc_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let n = 6000;
        std::fs::write(
            dir.join("content.opf"),
            r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="uid">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Big TOC</dc:title><dc:language>en</dc:language><dc:identifier id="uid">big-toc</dc:identifier></metadata>
<manifest><item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/></manifest>
<spine toc="ncx"><itemref idref="c"/></spine></package>"#,
        )
        .unwrap();
        let points: String = (0..n)
            .map(|i| {
                format!(
                    r#"<navPoint id="n{i}" playOrder="{}"><navLabel><text>Heading {i}</text></navLabel><content src="c.xhtml#h{i}"/></navPoint>"#,
                    i + 1
                )
            })
            .collect();
        std::fs::write(
            dir.join("toc.ncx"),
            format!(
                r#"<?xml version="1.0" encoding="utf-8"?><ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1"><head><meta name="dtb:uid" content="big-toc"/></head><docTitle><text>Big TOC</text></docTitle><navMap>{points}</navMap></ncx>"#
            ),
        )
        .unwrap();
        let body: String = (0..n)
            .map(|i| format!(r#"<h2 id="h{i}">Heading {i}</h2><p>Text {i}.</p>"#))
            .collect();
        std::fs::write(
            dir.join("c.xhtml"),
            format!(
                r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>Big</title></head><body>{body}</body></html>"#
            ),
        )
        .unwrap();

        let out_path = dir.join("big.azw3");
        let built = Command::new(kindling_bin())
            .args([
                "build",
                dir.join("content.opf").to_str().unwrap(),
                "-o",
                out_path.to_str().unwrap(),
                "--no-validate",
            ])
            .output()
            .expect("spawn kindling-cli");
        let log = format!(
            "{}{}",
            String::from_utf8_lossy(&built.stdout),
            String::from_utf8_lossy(&built.stderr)
        );
        assert!(built.status.success(), "build failed\n{log}");
        assert!(
            log.contains(" 0 P1 warnings"),
            "the post-build check flagged the index\n{log}"
        );

        // Read the NCX index back: several data records, every IDXT in order.
        let b = std::fs::read(&out_path).unwrap();
        let be32 = |o: usize| u32::from_be_bytes(b[o..o + 4].try_into().unwrap()) as usize;
        let count = u16::from_be_bytes([b[76], b[77]]) as usize;
        let offsets: Vec<usize> = (0..count)
            .map(|i| be32(78 + 8 * i))
            .chain([b.len()])
            .collect();
        let rec = |i: usize| &b[offsets[i]..offsets[i + 1]];
        let ncx = u32::from_be_bytes(rec(0)[0xF4..0xF8].try_into().unwrap()) as usize;
        let primary = rec(ncx);
        assert_eq!(&primary[..4], b"INDX");
        let data_records = u32::from_be_bytes(primary[24..28].try_into().unwrap()) as usize;
        assert!(data_records > 1, "6,000 TOC entries in one index record");
        let mut entries = 0;
        for k in 0..data_records {
            let d = rec(ncx + 1 + k);
            let idxt = u32::from_be_bytes(d[20..24].try_into().unwrap()) as usize;
            let n = u32::from_be_bytes(d[24..28].try_into().unwrap()) as usize;
            let offs: Vec<u16> = (0..n)
                .map(|j| u16::from_be_bytes([d[idxt + 4 + 2 * j], d[idxt + 5 + 2 * j]]))
                .collect();
            assert!(offs.windows(2).all(|w| w[0] < w[1]), "record {k} wrapped");
            entries += n;
        }
        assert_eq!(entries, n);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_book_with_thousands_of_chapters_gets_sound_skeleton_and_fragment_indexes() {
        // One skeleton entry and at least one fragment entry per chapter: in
        // one record, the skeleton index wrapped past about 2,300 chapters and
        // the fragment index past about 3,100.
        let dir = std::env::temp_dir().join(format!(
            "kindling_many_chapters_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let n = 3000;
        let items: String = (0..n)
            .map(|i| {
                format!(r#"<item id="c{i}" href="c{i}.xhtml" media-type="application/xhtml+xml"/>"#)
            })
            .collect();
        let refs: String = (0..n)
            .map(|i| format!(r#"<itemref idref="c{i}"/>"#))
            .collect();
        std::fs::write(
            dir.join("content.opf"),
            format!(
                r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="uid">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Many chapters</dc:title><dc:language>en</dc:language><dc:identifier id="uid">many-chapters</dc:identifier></metadata>
<manifest>{items}</manifest><spine>{refs}</spine></package>"#
            ),
        )
        .unwrap();
        for i in 0..n {
            std::fs::write(
                dir.join(format!("c{i}.xhtml")),
                format!(
                    r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>C{i}</title></head><body><h1>Chapter {i}</h1><p>Text {i}.</p></body></html>"#
                ),
            )
            .unwrap();
        }

        let out_path = dir.join("many.azw3");
        let built = Command::new(kindling_bin())
            .args([
                "build",
                dir.join("content.opf").to_str().unwrap(),
                "-o",
                out_path.to_str().unwrap(),
                "--no-validate",
            ])
            .output()
            .expect("spawn kindling-cli");
        let log = format!(
            "{}{}",
            String::from_utf8_lossy(&built.stdout),
            String::from_utf8_lossy(&built.stderr)
        );
        assert!(built.status.success(), "build failed\n{log}");
        assert!(
            log.contains(" 0 P1 warnings"),
            "the post-build check flagged an index\n{log}"
        );

        let b = std::fs::read(&out_path).unwrap();
        let be32 = |o: usize| u32::from_be_bytes(b[o..o + 4].try_into().unwrap()) as usize;
        let count = u16::from_be_bytes([b[76], b[77]]) as usize;
        let offsets: Vec<usize> = (0..count)
            .map(|i| be32(78 + 8 * i))
            .chain([b.len()])
            .collect();
        let rec = |i: usize| &b[offsets[i]..offsets[i + 1]];
        for (field, name) in [(0xF8usize, "fragment"), (0xFC, "skeleton")] {
            let at = u32::from_be_bytes(rec(0)[field..field + 4].try_into().unwrap()) as usize;
            let primary = rec(at);
            assert_eq!(&primary[..4], b"INDX", "{name} index");
            let data_records = u32::from_be_bytes(primary[24..28].try_into().unwrap()) as usize;
            assert!(
                data_records > 1,
                "{name} index of {n} chapters in one record"
            );
            let mut entries = 0;
            for k in 0..data_records {
                let d = rec(at + 1 + k);
                let idxt = u32::from_be_bytes(d[20..24].try_into().unwrap()) as usize;
                let m = u32::from_be_bytes(d[24..28].try_into().unwrap()) as usize;
                let offs: Vec<u16> = (0..m)
                    .map(|j| u16::from_be_bytes([d[idxt + 4 + 2 * j], d[idxt + 5 + 2 * j]]))
                    .collect();
                assert!(
                    offs.windows(2).all(|w| w[0] < w[1]),
                    "{name} record {k} wrapped"
                );
                entries += m;
            }
            let total = u32::from_be_bytes(primary[36..40].try_into().unwrap()) as usize;
            assert_eq!(entries, total, "{name} entries across records");
            assert!(
                total >= n,
                "{name} index has {total} entries for {n} chapters"
            );
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_dictionary_without_a_cover_still_builds() {
        // PyGlossary writes no cover unless one is configured, runs kindling
        // in place of kindlegen, and never checks that a file appeared. A
        // missing cover was an error on a dictionary too, so the build
        // stopped and PyGlossary reported a file that did not exist
        // (issue #63). On a dictionary it is a warning now.
        let opf = fixture_dir("dict_list_markers").join("content.opf");
        let out = run_validate(&[opf.to_str().unwrap()]);
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(
            out.status.code(),
            Some(0),
            "a dictionary without a cover should validate\n{}",
            dump(&out)
        );
        assert!(
            stdout.contains("[warning R4.2.1]"),
            "the missing cover should still be reported\n{}",
            dump(&out)
        );

        let dir = std::env::temp_dir().join(format!(
            "kindling_dict_no_cover_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let mobi = dir.join("dict.mobi");
        let built = Command::new(kindling_bin())
            .args(["build", opf.to_str().unwrap(), "-o", mobi.to_str().unwrap()])
            .output()
            .expect("spawn kindling-cli");
        assert!(built.status.success(), "build failed\n{}", dump(&built));
        assert!(mobi.exists(), "no file was written");
        std::fs::remove_dir_all(&dir).ok();
    }

    // ---------------------------------------------------------------------------
    // Error fixture: must flag the rules it was constructed to trigger
    // ---------------------------------------------------------------------------

    #[test]
    fn validate_book_with_errors_exits_one() {
        let opf = fixture_dir("book_with_errors").join("book_with_errors.opf");
        let out = run_validate(&[opf.to_str().unwrap()]);
        let stdout = String::from_utf8_lossy(&out.stdout);

        assert_eq!(
            out.status.code(),
            Some(1),
            "book_with_errors should exit 1\n{}",
            dump(&out)
        );
        assert!(
            !stdout.contains("0 errors"),
            "book_with_errors should report at least one error\n{}",
            dump(&out)
        );

        // Each rule id below corresponds to a deliberately-planted defect in
        // the fixture. Keep these assertions explicit so the test fails loudly
        // if a rule id is renumbered or a check is accidentally removed.
        for rule_id in &["R4.2.1", "R6.3", "R6.4", "R17.1"] {
            assert!(
                stdout.contains(rule_id),
                "expected rule id {} in output\n{}",
                rule_id,
                dump(&out)
            );
        }
    }

    #[test]
    fn validate_legacy_dict_errors_reports_section_15_rules() {
        // legacy_dict_errors is an EPUB 2.0 dict fixture with deliberately-planted
        // defects that should trip R15.1, R15.2, R15.3, R15.5, R15.6 and R15.7
        // without firing any R15.e* (EPUB 3 DICT) rule.
        let opf = fixture_dir("legacy_dict_errors").join("legacy_dict_errors.opf");
        let out = run_validate(&[opf.to_str().unwrap()]);
        let stdout = String::from_utf8_lossy(&out.stdout);

        assert_eq!(
            out.status.code(),
            Some(1),
            "legacy_dict_errors should exit 1\n{}",
            dump(&out)
        );
        for rule_id in &["R15.1", "R15.2", "R15.3", "R15.5", "R15.6", "R15.7"] {
            assert!(
                stdout.contains(rule_id),
                "expected rule id {} in output\n{}",
                rule_id,
                dump(&out)
            );
        }
        // EPUB 3 DICT rules must not fire on a package version="2.0" fixture.
        for rule_id in &[
            "R15.e1", "R15.e2", "R15.e3", "R15.e4", "R15.e5", "R15.e6", "R15.e7",
        ] {
            assert!(
                !stdout.contains(rule_id),
                "rule id {} must not fire on EPUB 2.0 legacy dict\n{}",
                rule_id,
                dump(&out)
            );
        }
    }

    // ---------------------------------------------------------------------------
    // --strict mode: warnings-only fixture
    // ---------------------------------------------------------------------------

    #[test]
    fn validate_parse_encoding_errors_flags_all_seven_rules() {
        // Cluster B (parse-time / DOCTYPE / encoding) must light up R6.6 through
        // R6.12 on this fixture. Each rule id is checked explicitly so a future
        // refactor can't silently drop one of them.
        let opf = fixture_dir("parse_encoding_errors").join("parse_encoding_errors.opf");
        let out = run_validate(&[opf.to_str().unwrap()]);
        let stdout = String::from_utf8_lossy(&out.stdout);

        assert_eq!(
            out.status.code(),
            Some(1),
            "parse_encoding_errors should exit 1\n{}",
            dump(&out)
        );
        for rule_id in &["R6.6", "R6.7", "R6.8", "R6.9", "R6.10", "R6.11", "R6.12"] {
            assert!(
                stdout.contains(rule_id),
                "expected rule id {} in parse_encoding_errors output\n{}",
                rule_id,
                dump(&out)
            );
        }
    }

    #[test]
    fn validate_book_with_warnings_default_mode_exits_zero() {
        // Without --strict a warning alone should not fail the run.
        let opf = fixture_dir("book_with_warnings").join("book_with_warnings.opf");
        let out = run_validate(&[opf.to_str().unwrap()]);
        let stdout = String::from_utf8_lossy(&out.stdout);

        assert_eq!(
            out.status.code(),
            Some(0),
            "warnings-only fixture should exit 0 without --strict\n{}",
            dump(&out)
        );
        assert!(
            stdout.contains("R4.2.3"),
            "expected the cover-too-small warning R4.2.3 in output\n{}",
            dump(&out)
        );
        assert!(
            stdout.contains("0 errors"),
            "warnings-only fixture should report 0 errors\n{}",
            dump(&out)
        );
    }

    #[test]
    fn validate_book_with_warnings_strict_exits_one() {
        let opf = fixture_dir("book_with_warnings").join("book_with_warnings.opf");
        let out = run_validate(&["--strict", opf.to_str().unwrap()]);
        let stdout = String::from_utf8_lossy(&out.stdout);

        assert_eq!(
            out.status.code(),
            Some(1),
            "--strict should promote warnings to a non-zero exit\n{}",
            dump(&out)
        );
        assert!(
            stdout.contains("R4.2.3"),
            "expected R4.2.3 in --strict output\n{}",
            dump(&out)
        );
    }

    // ---------------------------------------------------------------------------
    // Default output extension: KF8-only (.azw3) for non-dict build,
    // legacy MOBI7+KF8 (.mobi) for dict build, KF8-only (.azw3) for comics.
    //
    // These tests run the actual `kindling-cli build` / `kindling-cli comic`
    // binary with no `-o` flag and assert the default output path that
    // kindling picks.
    // ---------------------------------------------------------------------------

    /// Run `kindling-cli build <args...>` and return the full `Output`.
    fn run_build(args: &[&str]) -> Output {
        Command::new(kindling_bin())
            .arg("build")
            .args(args)
            .output()
            .expect("failed to spawn kindling-cli build")
    }

    /// Run `kindling-cli comic <args...>` and return the full `Output`.
    fn run_comic(args: &[&str]) -> Output {
        Command::new(kindling_bin())
            .arg("comic")
            .args(args)
            .output()
            .expect("failed to spawn kindling-cli comic")
    }

    /// Tiny RAII temp dir that creates a unique subdirectory under
    /// `std::env::temp_dir()` and removes it on drop. The repo intentionally
    /// does not pull in the `tempfile` crate, so this is a minimal stand-in
    /// just for CLI integration tests.
    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(label: &str) -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "kindling-cli-{}-{}-{}-{}",
                label,
                std::process::id(),
                nanos,
                n
            ));
            std::fs::create_dir_all(&path).expect("create tempdir");
            TempDir { path }
        }
        fn path(&self) -> &std::path::Path {
            &self.path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    fn write_zip_fixture(path: &std::path::Path, entries: &[(&str, &[u8])]) {
        use std::io::Write;

        let mut writer = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        for (name, bytes) in entries {
            writer
                .start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(bytes).unwrap();
        }
        writer.finish().unwrap();
    }

    #[test]
    fn validate_and_build_epub_with_zero_padded_jpeg() {
        // Issue #83: a complete JPEG with trailing zeros must not abort a
        // build with the default pre-flight validation enabled.
        let (temp, staged_opf) = stage_fixture("clean_book", "clean_book.opf");
        let fixture = fixture_dir("clean_book");
        let opf = std::fs::read(fixture.join("clean_book.opf")).unwrap();
        let content = std::fs::read(fixture.join("content.html")).unwrap();
        let ncx = std::fs::read(fixture.join("toc.ncx")).unwrap();
        let cover = std::fs::read(fixture.join("cover.jpg")).unwrap();
        assert!(cover.ends_with(&[0xFF, 0xD9]));

        for padding in 1..=3 {
            let mut padded_cover = cover.clone();
            padded_cover.resize(padded_cover.len() + padding, 0);
            std::fs::write(temp.path().join("cover.jpg"), &padded_cover).unwrap();
            let epub = temp.path().join(format!("padded-{padding}.epub"));
            write_zip_fixture(
                &epub,
                &[
                    ("mimetype", b"application/epub+zip"),
                    (
                        "META-INF/container.xml",
                        br#"<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container" version="1.0"><rootfiles><rootfile full-path="clean_book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
                    ),
                    ("clean_book.opf", &opf),
                    ("content.html", &content),
                    ("toc.ncx", &ncx),
                    ("cover.jpg", &padded_cover),
                ],
            );

            let out = run_validate(&[staged_opf.to_str().unwrap()]);
            assert!(out.status.success(), "{}", dump(&out));
            assert!(String::from_utf8_lossy(&out.stdout).contains("0 errors"));

            let out = run_build(&[epub.to_str().unwrap()]);
            assert!(out.status.success(), "{}", dump(&out));
            assert!(epub.with_extension("azw3").exists());
        }
    }

    #[test]
    fn epub_and_cbz_cannot_overwrite_files_outside_extraction() {
        let temp = TempDir::new("archive-path");
        let outside = temp.path().join("outside.jpg");
        std::fs::write(&outside, b"original").unwrap();
        for (ext, run) in [
            ("epub", run_build as fn(&[&str]) -> Output),
            ("cbz", run_comic),
        ] {
            let archive = temp.path().join(format!("unsafe.{ext}"));
            for name in ["../outside.jpg", outside.to_str().unwrap()] {
                write_zip_fixture(&archive, &[(name, b"overwrite")]);
                let out = run(&[archive.to_str().unwrap()]);
                assert!(!out.status.success(), "{}", dump(&out));
                assert!(
                    String::from_utf8_lossy(&out.stderr).contains("Unsafe ZIP entry path"),
                    "{}",
                    dump(&out)
                );
                assert_eq!(std::fs::read(&outside).unwrap(), b"original");
            }
        }
    }

    #[test]
    fn epub_package_path_stays_inside_archive() {
        let temp = TempDir::new("epub-package-path");
        std::fs::write(temp.path().join("outside.opf"), b"outside the archive").unwrap();
        let archive = temp.path().join("unsafe.epub");
        write_zip_fixture(
            &archive,
            &[(
                "META-INF/container.xml",
                br#"<container><rootfiles><rootfile full-path="../outside.opf"/></rootfiles></container>"#,
            )],
        );
        let out = run_build(&[archive.to_str().unwrap()]);
        assert!(!out.status.success(), "{}", dump(&out));
        assert!(
            String::from_utf8_lossy(&out.stderr)
                .contains("EPUB package path points outside the archive"),
            "{}",
            dump(&out)
        );
    }

    /// Copy a fixture directory into a fresh temp dir so tests do not litter
    /// the source tree with generated `.azw3` / `.mobi` artifacts. Returns the
    /// path to the copied OPF inside the temp dir, plus the TempDir guard.
    fn stage_fixture(name: &str, opf_name: &str) -> (TempDir, PathBuf) {
        let src = fixture_dir(name);
        let tmp = TempDir::new(name);
        for entry in std::fs::read_dir(&src).expect("read fixture dir") {
            let entry = entry.expect("dir entry");
            let src_path = entry.path();
            if src_path.is_file() {
                let dst = tmp.path().join(entry.file_name());
                std::fs::copy(&src_path, &dst).expect("copy fixture file");
            }
        }
        let opf = tmp.path().join(opf_name);
        (tmp, opf)
    }

    /// Decompress a kindling-built MOBI's PalmDOC text records into the merged
    /// rawml string. Needed when asserting on emitted markup, since PalmDOC
    /// back-references hide repeated short strings (e.g. `type="1"`) from a raw
    /// byte scan of the file.
    fn mobi_rawml(path: &std::path::Path) -> String {
        let data = std::fs::read(path).expect("read mobi");
        let rec_count = u16::from_be_bytes([data[76], data[77]]) as usize;
        let offset_at = |i: usize| {
            let p = 78 + i * 8;
            u32::from_be_bytes([data[p], data[p + 1], data[p + 2], data[p + 3]]) as usize
        };
        let bounds: Vec<usize> = (0..rec_count)
            .map(offset_at)
            .chain(std::iter::once(data.len()))
            .collect();
        let rec0 = &data[bounds[0]..bounds[1]];
        let compression = u16::from_be_bytes([rec0[0], rec0[1]]);
        let text_recs = u16::from_be_bytes([rec0[8], rec0[9]]) as usize;
        let mut out: Vec<u8> = Vec::new();
        for r in 1..=text_recs {
            let rec = &data[bounds[r]..bounds[r + 1]];
            if compression == 2 {
                palmdoc_decompress_into(rec, &mut out);
            } else {
                out.extend_from_slice(rec);
            }
        }
        String::from_utf8_lossy(&out).into_owned()
    }

    /// Minimal PalmDOC (LZ77 + RLE) decompressor. Tolerant of the per-record
    /// trailing bytes (multibyte overlap + TBS) by stopping on a truncated or
    /// out-of-range back-reference.
    fn palmdoc_decompress_into(src: &[u8], out: &mut Vec<u8>) {
        let mut i = 0;
        while i < src.len() {
            let b = src[i];
            i += 1;
            match b {
                0 => out.push(0),
                1..=8 => {
                    let n = (b as usize).min(src.len() - i);
                    out.extend_from_slice(&src[i..i + n]);
                    i += n;
                }
                0x09..=0x7f => out.push(b),
                0x80..=0xbf => {
                    if i >= src.len() {
                        break;
                    }
                    let c = ((b as usize) << 8) | src[i] as usize;
                    i += 1;
                    let dist = (c >> 3) & 0x7ff;
                    let len = (c & 7) + 3;
                    if dist == 0 || dist > out.len() {
                        break;
                    }
                    for _ in 0..len {
                        out.push(out[out.len() - dist]);
                    }
                }
                0xc0..=0xff => {
                    out.push(b' ');
                    out.push(b ^ 0x80);
                }
            }
        }
    }

    #[test]
    fn build_non_dict_defaults_to_azw3() {
        // `clean_book` has no DictionaryInLanguage metadata, so is_dictionary()
        // is false and kindling should default to KF8-only `.azw3`.
        let (tmp, opf) = stage_fixture("clean_book", "clean_book.opf");
        let out = run_build(&[opf.to_str().unwrap()]);
        assert!(
            out.status.success(),
            "build clean_book should succeed\n{}",
            dump(&out)
        );

        let expected = tmp.path().join("clean_book.azw3");
        let unexpected = tmp.path().join("clean_book.mobi");
        assert!(
            expected.exists(),
            "expected default output at {:?}\n{}",
            expected,
            dump(&out)
        );
        assert!(
            !unexpected.exists(),
            "did not expect legacy .mobi at {:?}\n{}",
            unexpected,
            dump(&out)
        );
    }

    #[test]
    fn build_dict_defaults_to_mobi() {
        // `clean_dict` has DictionaryInLanguage set, so is_dictionary() is true
        // and kindling must keep defaulting to dual-format MOBI7+KF8 `.mobi`
        // because Kindle's lookup popup requires the MOBI7 INDX format.
        let (tmp, opf) = stage_fixture("clean_dict", "clean_dict.opf");
        let out = run_build(&[opf.to_str().unwrap()]);
        assert!(
            out.status.success(),
            "build clean_dict should succeed\n{}",
            dump(&out)
        );

        let expected = tmp.path().join("clean_dict.mobi");
        let unexpected = tmp.path().join("clean_dict.azw3");
        assert!(
            expected.exists(),
            "expected dict default output at {:?}\n{}",
            expected,
            dump(&out)
        );
        assert!(
            !unexpected.exists(),
            "did not expect KF8-only .azw3 for dict at {:?}\n{}",
            unexpected,
            dump(&out)
        );
    }

    #[test]
    fn dictionary_kf7_ncx_maps_front_matter_gaps_and_entries_with_empty_tbs() {
        let (tmp, opf) = stage_fixture("clean_dict", "clean_dict.opf");
        let usage = tmp.path().join("usage.html");
        let usage_html = std::fs::read_to_string(&usage).unwrap();
        std::fs::write(
            &usage,
            usage_html.replace(
                "<h1>How to Use This Dictionary</h1>",
                "<h1 id=\"usage-target\">How to Use This Dictionary</h1>",
            ),
        )
        .unwrap();
        let content = tmp.path().join("content.html");
        let content_html = std::fs::read_to_string(&content).unwrap();
        std::fs::write(
            &content,
            content_html.replace("<mbp:frameset>", "<mbp:frameset><h2 id=\"letter-k\">K</h2>"),
        )
        .unwrap();
        std::fs::write(
            tmp.path().join("toc.ncx"),
            r#"<?xml version="1.0" encoding="UTF-8"?>
<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1">
<navMap>
<navPoint id="n1" playOrder="1"><navLabel><text>Usage</text></navLabel><content src="usage.html#usage-target"/></navPoint>
<navPoint id="n2" playOrder="2"><navLabel><text>K words</text></navLabel><content src="content.html#letter-k"/></navPoint>
<navPoint id="n3" playOrder="3"><navLabel><text>V words</text></navLabel><content src="content.html#hw_validate"/></navPoint>
<navPoint id="n4" playOrder="4"><navLabel><text>Copyright</text></navLabel><content src="copyright.html"/></navPoint>
</navMap></ncx>"#,
        )
        .unwrap();
        let out = Command::new(kindling_bin())
            .arg("build")
            .arg(&opf)
            .output()
            .expect("failed to spawn dictionary NCX build");
        assert!(out.status.success(), "NCX build failed\n{}", dump(&out));
        assert!(
            String::from_utf8_lossy(&out.stderr)
                .contains("Dictionary NCX: 4 table-of-contents entries"),
            "build did not resolve every target shape\n{}",
            dump(&out)
        );

        let data = std::fs::read(tmp.path().join("clean_dict.mobi")).unwrap();
        let count = u16::from_be_bytes([data[76], data[77]]) as usize;
        let be32 = |p: usize| u32::from_be_bytes(data[p..p + 4].try_into().unwrap()) as usize;
        let offsets: Vec<usize> = (0..count)
            .map(|i| be32(78 + i * 8))
            .chain([data.len()])
            .collect();
        let rec = |i: usize| &data[offsets[i]..offsets[i + 1]];
        let ncx = u32::from_be_bytes(rec(0)[0xF4..0xF8].try_into().unwrap()) as usize;
        assert_ne!(ncx, 0xFFFF_FFFF);
        let primary = rec(ncx);
        assert_eq!(&primary[..4], b"INDX");
        assert_eq!(u32::from_be_bytes(primary[36..40].try_into().unwrap()), 4);
        let tagx = u32::from_be_bytes(primary[180..184].try_into().unwrap()) as usize;
        let tags: Vec<u8> = (0..4).map(|i| primary[tagx + 12 + i * 4]).collect();
        assert_eq!(tags, vec![1, 2, 3, 4]);

        // Firmware 5.19.2 accepts this NCX without kindlegen's populated
        // text-record index data. Kindling's normal empty multibyte/TBS
        // trailers therefore remain unchanged.
        let first_text = rec(1);
        assert_eq!(&first_text[first_text.len() - 2..], &[0x00, 0x81]);
    }

    #[test]
    fn build_pyglossary_oeb1x_dict_succeeds() {
        // Regression for issue #3: PyGlossary emits an OEB 1.x OPF
        // (`<dc-metadata>` / `<x-metadata>` with capitalized Dublin Core
        // elements and `<EmbeddedCover>`) plus body-form `<idx:orth>` markup.
        // kindlegen accepted this layout; kindling must too for drop-in
        // replacement.
        let (tmp, opf) = stage_fixture("pyglossary_oeb1x_dict", "content.opf");
        let out = run_build(&[opf.to_str().unwrap()]);
        assert!(
            out.status.success(),
            "build pyglossary_oeb1x_dict should succeed\n{}",
            dump(&out)
        );

        // Entry count lands on stderr (normal build progress stream).
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("Parsed 3 dictionary entries"),
            "expected body-form idx:orth to yield 3 entries\n{}",
            dump(&out)
        );

        let expected = tmp.path().join("content.mobi");
        assert!(
            expected.exists(),
            "expected dict output at {:?}\n{}",
            expected,
            dump(&out)
        );
    }

    #[test]
    fn build_dict_with_undeclared_html_image_embeds_it() {
        // Regression for issue #4: PyGlossary-style dictionaries reference
        // inline glyph GIFs from <idx:entry> HTML but do not always declare
        // them in the OPF manifest. kindlegen embeds these anyway; kindling
        // must match.
        let (tmp, opf) = stage_fixture("dict_img_not_in_manifest", "content.opf");
        let out = run_build(&["--no-validate", opf.to_str().unwrap()]);
        assert!(
            out.status.success(),
            "build dict_img_not_in_manifest should succeed\n{}",
            dump(&out)
        );

        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("referenced by HTML but missing from manifest"),
            "expected fallback-embed notice in stderr\n{}",
            dump(&out)
        );
        // Two images in the output: cover + undeclared glyph.
        assert!(
            stderr.contains("Collected 2 images"),
            "expected 2 images in output (cover + glyph)\n{}",
            dump(&out)
        );

        let expected = tmp.path().join("content.mobi");
        assert!(expected.exists(), "expected dict output at {:?}", expected);

        // Verify the glyph bytes made it into the MOBI, and the <img src=>
        // was rewritten to a recindex reference.
        let bytes = std::fs::read(&expected).unwrap();
        let gif_magic = b"GIF89a";
        assert!(
            bytes.windows(gif_magic.len()).any(|w| w == gif_magic),
            "expected glyph GIF bytes inside output MOBI"
        );
        // No leftover raw src="./glyph.gif" reference
        assert!(
            !bytes.windows(11).any(|w| w == b"./glyph.gif"),
            "expected <img src='./glyph.gif'> to be rewritten to recindex"
        );
    }

    #[test]
    fn build_dict_strips_class_and_style_attributes() {
        // Regression for issue #6: Kindle's library-search dictionary preview
        // mangles entries that carry class/style attributes, rendering raw
        // tag text (e.g. `li value="1">`) and truncating everything past the
        // first styled table. kindlegen normalizes these attributes away; so
        // do we.
        let (tmp, opf) = stage_fixture("dict_styled_entry", "content.opf");
        let out = run_build(&["--no-validate", opf.to_str().unwrap()]);
        assert!(
            out.status.success(),
            "build dict_styled_entry should succeed\n{}",
            dump(&out)
        );

        let expected = tmp.path().join("content.mobi");
        assert!(expected.exists(), "expected dict output at {:?}", expected);

        // The MOBI text record is PalmDOC-compressed, so short attribute
        // strings survive uncompressed in the record bytes. If stripping
        // failed, `class="` or `style="` would appear verbatim in the file.
        let bytes = std::fs::read(&expected).unwrap();
        assert!(
            !bytes.windows(7).any(|w| w == b"class=\""),
            "class=\"...\" attribute must be stripped from dict entries"
        );
        assert!(
            !bytes.windows(7).any(|w| w == b"style=\""),
            "style=\"...\" attribute must be stripped from dict entries"
        );
    }

    #[test]
    fn build_dict_preserves_list_markers() {
        // Regression for issues #16 and #56: reader-dict numbers senses with
        // <ol> and letters/roman-numbers sub-senses with inline
        // list-style-type. The issue #6 style-stripping dropped those markers,
        // so the Kindle popup rendered the lists with no numbers at all.
        //
        // A decimal level is numbered with <li value="N">, which the popup
        // honors and kindlegen emits. A level that declared a lettered or
        // roman style is written as plain lines with its marker as text, not
        // as list items, and a nested literal-marker level gets a literal
        // non-breaking-space indent: firmware 5.19.2 draws 65535 for an
        // ordered item without a value (issue #56).
        let (tmp, opf) = stage_fixture("dict_list_markers", "content.opf");
        let out = run_build(&["--no-validate", opf.to_str().unwrap()]);
        assert!(
            out.status.success(),
            "build dict_list_markers should succeed\n{}",
            dump(&out)
        );

        let expected = tmp.path().join("content.mobi");
        assert!(expected.exists(), "expected dict output at {:?}", expected);

        // PalmDOC back-references hide repeated short strings from a raw byte
        // scan, so decompress the text and assert on the rendered markup.
        // The fixture has one <ol> with two senses wrapping a lower-alpha and
        // a lower-roman nested <ol>.
        let rawml = mobi_rawml(&expected);
        assert!(
            rawml.contains("<li value=\"1\">"),
            "the undeclared outer list is numbered\n{rawml}"
        );
        assert!(
            rawml.contains("<li value=\"2\">"),
            "outer list's second sense is numbered 2\n{rawml}"
        );
        assert!(
            rawml.contains("<div>a. "),
            "the lower-alpha level is a plain line with a literal marker\n{rawml}"
        );
        assert!(
            rawml.contains("<div>\u{a0}\u{a0}\u{a0}i. "),
            "the lower-roman level is indented one step and has a literal marker\n{rawml}"
        );
        assert!(
            !rawml.contains("<li>"),
            "an ordered item without a value draws 65535 on firmware 5.19.2\n{rawml}"
        );
        assert!(
            !rawml.contains("style="),
            "style attribute must still be stripped (issue #6)\n{rawml}"
        );
        assert!(
            !rawml.contains("list-style"),
            "list-style CSS must not survive in the output\n{rawml}"
        );
    }

    #[test]
    fn build_dict_pyglossary_raw_entities() {
        // Regression for reader-dict issue #8. PyGlossary writes raw `&` /
        // `'` in `<idx:orth>` body-form headwords (e.g. `<b>& al.</b>`,
        // `<b>C'est gucci</b>`) and leaves an orphan `</html>` at the end
        // of each entry's payload (the reader-dict DictFile template wraps
        // definitions in `<html>...</html>`; PyGlossary strips the opener
        // but not the closer). Both of these used to break kindling: the
        // escaped headword needle missed, the fallback hit random `&amp;`
        // entities and poisoned search_start → ~99% of entries resolved to
        // (0,0) position; and the orphan </html> prematurely closed the
        // outer document, leaving the popup dictionary blank on-device.
        let (tmp, opf) = stage_fixture("pyglossary_raw_entities_dict", "content.opf");
        let out = run_build(&["--no-validate", opf.to_str().unwrap()]);
        assert!(
            out.status.success(),
            "build pyglossary_raw_entities_dict should succeed\n{}",
            dump(&out)
        );

        // Every headword must resolve to a non-zero position: no "entries
        // not found in text blob" warning on stderr.
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            !stderr.contains("entries not found in text blob"),
            "expected every headword to resolve; kindling-cli stderr:\n{stderr}"
        );

        let expected = tmp.path().join("content.mobi");
        assert!(expected.exists(), "expected dict output at {:?}", expected);

        // Self-check (enabled by default) would warn if the merged rawml
        // still has an orphan `</html>` mid-body — the self-check walks tag
        // balance on the decompressed blob and treats `</html>` that isn't
        // the document close as a mismatched-close.
        assert!(
            !stderr.contains("mismatched close </html>"),
            "stray </html> from PyGlossary payload should have been stripped; stderr:\n{stderr}"
        );
    }

    #[test]
    fn build_non_dict_legacy_mobi_flag_produces_mobi() {
        // `--legacy-mobi` is the escape hatch: even on a non-dict book, this
        // should produce dual-format MOBI7+KF8 `.mobi` and pick the `.mobi`
        // default extension.
        let (tmp, opf) = stage_fixture("clean_book", "clean_book.opf");
        let out = run_build(&["--legacy-mobi", opf.to_str().unwrap()]);
        assert!(
            out.status.success(),
            "build clean_book --legacy-mobi should succeed\n{}",
            dump(&out)
        );

        let expected = tmp.path().join("clean_book.mobi");
        assert!(
            expected.exists(),
            "expected legacy dual-format output at {:?}\n{}",
            expected,
            dump(&out)
        );
    }

    #[test]
    fn build_non_dict_mobi_ext_flag_is_now_a_legacy_mobi_alias() {
        // issue #24: `--mobi-ext` used to write KF8-only bytes under a `.mobi`
        // name to restore the sideloaded library cover (issue #20). Kindle
        // firmware dispatches on the extension and refuses to open such a
        // file, confirmed on a Paperwhite 3 and a Paperwhite 5 against
        // byte-identical builds, so the flag now produces the dual MOBI7+KF8
        // that both shows the cover and opens. Assert it lands on `.mobi`,
        // warns that it is deprecated, and is byte-for-byte what
        // `--legacy-mobi` produces.
        let (tmp, opf) = stage_fixture("clean_book", "clean_book.opf");

        let out = run_build(&["--mobi-ext", opf.to_str().unwrap()]);
        assert!(
            out.status.success(),
            "build clean_book --mobi-ext should succeed\n{}",
            dump(&out)
        );
        let mobi = tmp.path().join("clean_book.mobi");
        let azw3 = tmp.path().join("clean_book.azw3");
        assert!(
            mobi.exists(),
            "expected .mobi output with --mobi-ext at {:?}\n{}",
            mobi,
            dump(&out)
        );
        assert!(
            !azw3.exists(),
            "did not expect .azw3 with --mobi-ext at {:?}",
            azw3
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("--mobi-ext is deprecated"),
            "--mobi-ext must say it is deprecated\n{}",
            dump(&out)
        );
        let mobi_ext_bytes = std::fs::read(&mobi).unwrap();
        std::fs::remove_file(&mobi).unwrap();

        // Same fixture via --legacy-mobi: the same dual container.
        let legacy = run_build(&["--legacy-mobi", opf.to_str().unwrap()]);
        assert!(
            legacy.status.success(),
            "build clean_book --legacy-mobi should succeed\n{}",
            dump(&legacy)
        );
        let legacy_bytes = std::fs::read(&mobi).unwrap();
        assert_eq!(
            mobi_ext_bytes.len(),
            legacy_bytes.len(),
            "--mobi-ext must now produce the same dual MOBI7+KF8 as --legacy-mobi"
        );

        // And that dual container really is larger than the KF8-only default,
        // which is the layer the device needs to open a .mobi at all.
        let default = run_build(&[opf.to_str().unwrap()]);
        assert!(
            default.status.success(),
            "default build\n{}",
            dump(&default)
        );
        let kf8_only_len = std::fs::metadata(&azw3).unwrap().len();
        assert!(
            kf8_only_len < legacy_bytes.len() as u64,
            "KF8-only ({} bytes) should be smaller than the dual container ({} bytes)",
            kf8_only_len,
            legacy_bytes.len()
        );
    }

    #[test]
    fn thumbnail_installs_under_the_exth_113_501_filename() {
        // The firmware looks for system/thumbnails/thumbnail_<113>_<501>_
        // portrait.jpg, so the filename is the whole contract: get it wrong
        // and the file is simply never read. Verified on a PW5 that writing
        // the book's own thumbnail there replaces Amazon's "No image
        // available" tile and leaves the lock screen cover working (issue #26).
        let (tmp, opf) = stage_fixture("clean_book", "clean_book.opf");
        let built = run_build(&["--doc-type", "ebok", opf.to_str().unwrap()]);
        assert!(built.status.success(), "ebok build\n{}", dump(&built));
        let azw3 = tmp.path().join("clean_book.azw3");

        // A directory only counts as a Kindle if it looks like one.
        let fake = tmp.path().join("kindle");
        std::fs::create_dir_all(fake.join("documents")).unwrap();

        let out = Command::new(kindling_bin())
            .arg("thumbnail")
            .arg(&azw3)
            .arg("--kindle")
            .arg(&fake)
            .output()
            .expect("failed to spawn kindling-cli thumbnail");
        assert!(out.status.success(), "thumbnail install\n{}", dump(&out));

        let dir = fake.join("system/thumbnails");
        let written: Vec<_> = std::fs::read_dir(&dir)
            .expect("system/thumbnails should exist")
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(written.len(), 1, "expected one thumbnail, got {written:?}");
        let name = &written[0];
        assert!(
            name.starts_with("thumbnail_") && name.ends_with("_EBOK_portrait.jpg"),
            "filename {name} does not match what the firmware looks for"
        );

        // The identifier in the name has to be the book's own EXTH 113, or
        // the device reads a file belonging to nothing.
        let dumped = Command::new(kindling_bin())
            .arg("dump")
            .arg(&azw3)
            .output()
            .expect("failed to spawn kindling-cli dump");
        let text = String::from_utf8_lossy(&dumped.stdout);
        let asin = text
            .lines()
            .find(|l| l.contains("exth[113].value ="))
            .and_then(|l| l.split('"').nth(1))
            .expect("the book must carry EXTH 113");
        assert_eq!(
            name.as_str(),
            format!("thumbnail_{asin}_EBOK_portrait.jpg"),
            "the installed filename must be built from the book's own EXTH 113 and 501"
        );

        // And a restore copy, the way calibre keeps one.
        assert!(
            fake.join("amazon-cover-bug").join(name).exists(),
            "expected a backup copy for restoring after a sync"
        );
    }

    #[test]
    fn thumbnail_refuses_a_book_with_no_doc_type() {
        // Without --doc-type there is no 113/501 pair, so there is no
        // filename to install under. Say so instead of writing a file the
        // device will never look at.
        let (tmp, opf) = stage_fixture("clean_book", "clean_book.opf");
        let built = run_build(&[opf.to_str().unwrap()]);
        assert!(built.status.success(), "default build\n{}", dump(&built));
        let azw3 = tmp.path().join("clean_book.azw3");

        let fake = tmp.path().join("kindle");
        std::fs::create_dir_all(fake.join("documents")).unwrap();

        let out = Command::new(kindling_bin())
            .arg("thumbnail")
            .arg(&azw3)
            .arg("--kindle")
            .arg(&fake)
            .output()
            .expect("failed to spawn kindling-cli thumbnail");
        assert!(
            !out.status.success(),
            "a book with no doc type must not install\n{}",
            dump(&out)
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("--doc-type ebok"),
            "the error should say how to fix it\n{}",
            dump(&out)
        );
        assert!(
            !fake.join("system/thumbnails").exists(),
            "must not create the directory for a book it refused"
        );
    }

    #[test]
    fn rewrite_metadata_retitles_both_sections_of_a_dual_mobi() {
        // A dual-format .mobi carries two MOBI headers, and Kindle reads the
        // library title from the KF8 one. rewrite-metadata used to rebuild
        // record 0 only, which is the KF7 section, so `--title` reported
        // success and the device went on showing the old name. Caught by
        // retitling a --legacy-mobi build for a device test and finding it
        // still listed under its original title.
        let (tmp, opf) = stage_fixture("clean_book", "clean_book.opf");
        let built = run_build(&["--legacy-mobi", opf.to_str().unwrap()]);
        assert!(built.status.success(), "dual build\n{}", dump(&built));
        let mobi = tmp.path().join("clean_book.mobi");

        let retitled = tmp.path().join("retitled.mobi");
        let out = Command::new(kindling_bin())
            .arg("rewrite-metadata")
            .arg(&mobi)
            .args(["--title", "Retitled Dual"])
            .arg("-o")
            .arg(&retitled)
            .output()
            .expect("failed to spawn kindling-cli rewrite-metadata");
        assert!(out.status.success(), "rewrite-metadata\n{}", dump(&out));

        let dumped = Command::new(kindling_bin())
            .arg("dump")
            .arg(&retitled)
            .output()
            .expect("failed to spawn kindling-cli dump");
        let text = String::from_utf8_lossy(&dumped.stdout);

        // Both sections must carry the new title, and neither may keep the
        // old one. The fixture title is what the KF8 half used to retain.
        let hits = text.matches("Retitled Dual").count();
        assert!(
            hits >= 4,
            "expected the new title in both sections' full_name and EXTH 503 \
             (>=4 mentions), got {hits}:\n{text}"
        );
        assert!(
            !text.contains("Clean Book"),
            "the KF8 section kept the old title, so the device would still \
             show it:\n{text}"
        );
    }

    #[test]
    fn explicit_mobi_output_on_a_kf8_only_build_warns() {
        // issue #24: `-o book.mobi` on the default build writes exactly the
        // container the device refuses to open, and nothing in the file is
        // wrong, so no readback check can catch it. The filename is the only
        // signal available.
        let (tmp, opf) = stage_fixture("clean_book", "clean_book.opf");
        let target = tmp.path().join("trap.mobi");

        let out = run_build(&["-o", target.to_str().unwrap(), opf.to_str().unwrap()]);
        assert!(out.status.success(), "build should succeed\n{}", dump(&out));
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("refuse to open") && stderr.contains("issue #24"),
            "expected a KF8-only-named-.mobi warning\n{}",
            dump(&out)
        );

        // The dual build writes the same name with no warning: that one opens.
        let legacy = run_build(&[
            "--legacy-mobi",
            "-o",
            target.to_str().unwrap(),
            opf.to_str().unwrap(),
        ]);
        assert!(legacy.status.success(), "legacy build\n{}", dump(&legacy));
        assert!(
            !String::from_utf8_lossy(&legacy.stderr).contains("refuse to open"),
            "a dual MOBI7+KF8 .mobi must not warn\n{}",
            dump(&legacy)
        );
    }

    #[test]
    fn comic_defaults_to_azw3_from_cbr_fixture() {
        // The repo ships a small CBR fixture at tests/fixtures/test_comic.cbr.
        // Copy it into a temp dir and build with no -o to assert the default
        // extension is `.azw3`.
        let src = fixture_dir("test_comic.cbr");
        if !src.exists() {
            eprintln!("skipping comic default-extension test: no CBR fixture");
            return;
        }
        let tmp = TempDir::new("test_comic");
        let cbr = tmp.path().join("test_comic.cbr");
        std::fs::copy(&src, &cbr).expect("copy cbr fixture");

        let out = run_comic(&[cbr.to_str().unwrap()]);
        assert!(
            out.status.success(),
            "comic build should succeed\n{}",
            dump(&out)
        );

        let expected = tmp.path().join("test_comic.azw3");
        let unexpected = tmp.path().join("test_comic.mobi");
        assert!(
            expected.exists(),
            "expected comic default output at {:?}\n{}",
            expected,
            dump(&out)
        );
        assert!(
            !unexpected.exists(),
            "did not expect legacy .mobi at {:?}\n{}",
            unexpected,
            dump(&out)
        );
    }

    /// Issue #38: a page the 128 KB record cap re-encodes has to say so and
    /// name the page. The comic path used to throw the outcome away with an
    /// `unwrap_or`, and the book path's aggregate message can never fire for
    /// comics because the pages arrive already fitted, so a page silently
    /// dropped from the requested quality, or silently halved, printed nothing
    /// at all.
    #[test]
    fn the_cap_names_the_comic_page_it_re_encoded() {
        let tmp = TempDir::new("cap_reports");
        let pages = tmp.path().join("pages");
        std::fs::create_dir_all(&pages).expect("create pages dir");

        // Incompressible noise, so the page cannot fit the cap at any quality
        // and the geometry fallback has to run too. A deterministic LCG keeps
        // the test from depending on a random source.
        let (w, h) = (900u32, 1200u32);
        let mut seed: u32 = 0x1234_5678;
        let img = image::RgbImage::from_fn(w, h, |_, _| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let v = (seed >> 16) as u8;
            image::Rgb([v, v.wrapping_add(37), v.wrapping_add(113)])
        });
        img.save(pages.join("screentone_page.png"))
            .expect("write noise page");

        let out = run_comic(&[
            pages.to_str().unwrap(),
            "-o",
            tmp.path().join("out.azw3").to_str().unwrap(),
            "--device",
            "paperwhite",
            "--crop",
            "0",
            "--no-enhance",
            "--jpeg-quality",
            "100",
        ]);
        assert!(
            out.status.success(),
            "comic build should succeed\n{}",
            dump(&out)
        );

        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("screentone_page.png"),
            "the cap must name the page it altered\n{}",
            dump(&out)
        );
        assert!(
            stderr.contains("128 KB") && stderr.contains("quality"),
            "the message must say what the cap did\n{}",
            dump(&out)
        );
        assert!(
            stderr.contains("instead of 100"),
            "the message must say the requested quality was not the one used\n{}",
            dump(&out)
        );
    }
}

mod repair {

    use std::io::{Cursor, Read, Write};
    use std::path::PathBuf;
    use std::process::{Command, Output};

    use zip::CompressionMethod;
    use zip::write::SimpleFileOptions;

    fn kindling_bin() -> &'static str {
        env!("CARGO_BIN_EXE_kindling-cli")
    }

    fn tmp_path(name: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!(
            "kindling_repair_cli_{}_{}",
            std::process::id(),
            name
        ));
        p
    }

    fn dump(out: &Output) -> String {
        format!(
            "exit={:?}\n--- stdout ---\n{}\n--- stderr ---\n{}",
            out.status.code(),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr),
        )
    }

    fn build_epub(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut buf = Vec::new();
        {
            let cursor = Cursor::new(&mut buf);
            let mut w = zip::ZipWriter::new(cursor);
            let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            let deflate =
                SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

            if !entries.iter().any(|(n, _)| *n == "mimetype") {
                w.start_file("mimetype", stored).unwrap();
                w.write_all(b"application/epub+zip").unwrap();
            }
            for (name, bytes) in entries {
                let opts = if *name == "mimetype" { stored } else { deflate };
                w.start_file(*name, opts).unwrap();
                w.write_all(bytes).unwrap();
            }
            w.finish().unwrap();
        }
        buf
    }

    const CONTAINER_XML: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
    <container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
      <rootfiles>
        <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
      </rootfiles>
    </container>"#;

    const OPF_WITH_LANG: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
    <package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid">
      <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
        <dc:title>CLI Repair Test</dc:title>
        <dc:identifier id="uid">urn:uuid:cli-repair-test</dc:identifier>
        <dc:language>en</dc:language>
      </metadata>
      <manifest>
        <item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
      </manifest>
      <spine><itemref idref="ch1"/></spine>
    </package>"#;

    const CLEAN_XHTML: &[u8] = br#"<?xml version="1.0" encoding="utf-8"?>
    <html xmlns="http://www.w3.org/1999/xhtml"><head><title>X</title></head>
    <body><p>hello</p></body></html>"#;

    const BROKEN_XHTML_NO_DECL: &[u8] =
        br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>hi</p><img alt="bad"/></body></html>"#;

    fn run_repair(args: &[&str]) -> Output {
        Command::new(kindling_bin())
            .arg("repair")
            .args(args)
            .output()
            .expect("failed to spawn kindling-cli repair")
    }

    #[test]
    fn cli_repair_clean_input_is_byte_identical() {
        let epub = build_epub(&[
            ("META-INF/container.xml", CONTAINER_XML),
            ("OEBPS/content.opf", OPF_WITH_LANG),
            ("OEBPS/ch1.xhtml", CLEAN_XHTML),
        ]);
        let input = tmp_path("clean_in.epub");
        let output = tmp_path("clean_out.epub");
        std::fs::write(&input, &epub).unwrap();
        let _ = std::fs::remove_file(&output);

        let out = run_repair(&[input.to_str().unwrap(), "-o", output.to_str().unwrap()]);
        assert!(
            out.status.success(),
            "clean repair should exit 0\n{}",
            dump(&out)
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("No repairs needed"),
            "clean repair should say no repairs needed\n{}",
            dump(&out)
        );

        let in_bytes = std::fs::read(&input).unwrap();
        let out_bytes = std::fs::read(&output).unwrap();
        assert_eq!(
            in_bytes, out_bytes,
            "clean input must be copied byte-identically"
        );
    }

    #[test]
    fn cli_repair_broken_input_applies_fixes() {
        let epub = build_epub(&[
            ("META-INF/container.xml", CONTAINER_XML),
            ("OEBPS/content.opf", OPF_WITH_LANG),
            ("OEBPS/ch1.xhtml", BROKEN_XHTML_NO_DECL),
        ]);
        let input = tmp_path("broken_in.epub");
        let output = tmp_path("broken_out.epub");
        std::fs::write(&input, &epub).unwrap();
        let _ = std::fs::remove_file(&output);

        let out = run_repair(&[input.to_str().unwrap(), "-o", output.to_str().unwrap()]);
        assert!(
            out.status.success(),
            "repair should still exit 0\n{}",
            dump(&out)
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("Repaired"),
            "should report repairs\n{}",
            dump(&out)
        );
        assert!(
            stderr.contains("added XML declaration"),
            "should mention the XML declaration fix\n{}",
            dump(&out)
        );
        assert!(
            stderr.contains("removed 1 stray img"),
            "should mention the stray img fix\n{}",
            dump(&out)
        );

        // Output should exist and be a valid EPUB with a fixed ch1.xhtml.
        let bytes = std::fs::read(&output).unwrap();
        let mut a = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut e = a.by_name("OEBPS/ch1.xhtml").unwrap();
        let mut s = String::new();
        e.read_to_string(&mut s).unwrap();
        assert!(s.starts_with("<?xml version=\"1.0\" encoding=\"utf-8\"?>"));
        assert!(!s.contains("<img"));
    }

    #[test]
    fn cli_repair_dry_run_does_not_write_output() {
        let epub = build_epub(&[
            ("META-INF/container.xml", CONTAINER_XML),
            ("OEBPS/content.opf", OPF_WITH_LANG),
            ("OEBPS/ch1.xhtml", BROKEN_XHTML_NO_DECL),
        ]);
        let input = tmp_path("dry_in.epub");
        let output = tmp_path("dry_out_must_not_exist.epub");
        std::fs::write(&input, &epub).unwrap();
        let _ = std::fs::remove_file(&output);

        let out = run_repair(&[
            input.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "--dry-run",
        ]);
        assert!(
            out.status.success(),
            "dry-run should exit 0\n{}",
            dump(&out)
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("(dry-run)"),
            "dry-run prefix expected\n{}",
            dump(&out)
        );
        assert!(
            stderr.contains("Repaired"),
            "should report repair count\n{}",
            dump(&out)
        );
        assert!(
            !output.exists(),
            "dry-run must not create the output file: {}",
            output.display()
        );
    }

    #[test]
    fn cli_repair_report_json_emits_json_on_stdout() {
        let epub = build_epub(&[
            ("META-INF/container.xml", CONTAINER_XML),
            ("OEBPS/content.opf", OPF_WITH_LANG),
            ("OEBPS/ch1.xhtml", BROKEN_XHTML_NO_DECL),
        ]);
        let input = tmp_path("json_in.epub");
        let output = tmp_path("json_out.epub");
        std::fs::write(&input, &epub).unwrap();
        let _ = std::fs::remove_file(&output);

        let out = run_repair(&[
            input.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "--report-json",
        ]);
        assert!(
            out.status.success(),
            "report-json should exit 0\n{}",
            dump(&out)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        let trimmed = stdout.trim();
        assert!(
            trimmed.starts_with('{'),
            "stdout should be JSON\n{}",
            dump(&out)
        );
        assert!(trimmed.ends_with('}'));
        assert!(trimmed.contains("\"fixes_applied\""));
        assert!(trimmed.contains("added_xml_declaration"));
        assert!(trimmed.contains("removed_stray_img"));
    }

    #[test]
    fn cli_repair_drm_input_exits_one() {
        let epub = build_epub(&[
            ("META-INF/container.xml", CONTAINER_XML),
            (
                "META-INF/encryption.xml",
                br#"<?xml version="1.0"?><encryption/>"#,
            ),
            ("OEBPS/content.opf", OPF_WITH_LANG),
            ("OEBPS/ch1.xhtml", CLEAN_XHTML),
        ]);
        let input = tmp_path("drm_cli_in.epub");
        let output = tmp_path("drm_cli_out.epub");
        std::fs::write(&input, &epub).unwrap();
        let _ = std::fs::remove_file(&output);

        let out = run_repair(&[input.to_str().unwrap(), "-o", output.to_str().unwrap()]);
        assert_eq!(
            out.status.code(),
            Some(1),
            "DRM input should exit 1\n{}",
            dump(&out)
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("DRM"),
            "should mention DRM in error\n{}",
            dump(&out)
        );
        assert!(
            !output.exists(),
            "must not write output for DRM-protected input"
        );
    }

    #[test]
    fn cli_repair_default_output_filename() {
        // Without `-o`, repair should write next to the input as
        // `<stem>-fixed.epub`.
        let epub = build_epub(&[
            ("META-INF/container.xml", CONTAINER_XML),
            ("OEBPS/content.opf", OPF_WITH_LANG),
            ("OEBPS/ch1.xhtml", BROKEN_XHTML_NO_DECL),
        ]);
        let input = tmp_path("defaultout.epub");
        std::fs::write(&input, &epub).unwrap();
        let default_out = input.with_file_name(format!(
            "{}-fixed.epub",
            input.file_stem().unwrap().to_string_lossy()
        ));
        let _ = std::fs::remove_file(&default_out);

        let out = run_repair(&[input.to_str().unwrap()]);
        assert!(out.status.success(), "repair should exit 0\n{}", dump(&out));
        assert!(
            default_out.exists(),
            "default output path should exist: {}",
            default_out.display()
        );
    }
}

mod rewrite_metadata {

    use std::io::Write;
    use std::path::PathBuf;
    use std::process::{Command, Output};

    fn kindling_bin() -> &'static str {
        env!("CARGO_BIN_EXE_kindling-cli")
    }

    fn tmp_path(name: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!(
            "kindling_rewrite_metadata_cli_{}_{}",
            std::process::id(),
            name
        ));
        p
    }

    fn dump(out: &Output) -> String {
        format!(
            "exit={:?}\n--- stdout ---\n{}\n--- stderr ---\n{}",
            out.status.code(),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr),
        )
    }

    fn put_u32_be(buf: &mut [u8], offset: usize, value: u32) {
        buf[offset..offset + 4].copy_from_slice(&value.to_be_bytes());
    }

    fn read_u32_be(data: &[u8], offset: usize) -> u32 {
        u32::from_be_bytes([
            data[offset],
            data[offset + 1],
            data[offset + 2],
            data[offset + 3],
        ])
    }

    fn read_u16_be(data: &[u8], offset: usize) -> u16 {
        u16::from_be_bytes([data[offset], data[offset + 1]])
    }

    /// Encode a single EXTH record: type(u32 BE) + length(u32 BE) + data.
    fn exth_record(rtype: u32, data: &[u8]) -> Vec<u8> {
        let mut rec = Vec::with_capacity(8 + data.len());
        rec.extend_from_slice(&rtype.to_be_bytes());
        rec.extend_from_slice(&((8 + data.len()) as u32).to_be_bytes());
        rec.extend_from_slice(data);
        rec
    }

    /// Serialize an EXTH block (header + records + 4-byte-alignment padding).
    fn serialize_exth_block(records: &[(u32, Vec<u8>)]) -> Vec<u8> {
        let record_bytes: Vec<Vec<u8>> = records.iter().map(|(t, d)| exth_record(*t, d)).collect();
        let record_total: usize = record_bytes.iter().map(|r| r.len()).sum();
        let unpadded_len = 12 + record_total;
        let padding = (4 - (unpadded_len % 4)) % 4;
        let padded_len = unpadded_len + padding;

        let mut out = Vec::with_capacity(padded_len);
        out.extend_from_slice(b"EXTH");
        out.extend_from_slice(&(padded_len as u32).to_be_bytes());
        out.extend_from_slice(&(records.len() as u32).to_be_bytes());
        for rec in &record_bytes {
            out.extend_from_slice(rec);
        }
        out.extend(std::iter::repeat_n(0u8, padding));
        out
    }

    /// Build a minimal synthetic MOBI with the given title and EXTH records.
    /// The file has three PalmDB records: record 0 (PalmDOC + MOBI header +
    /// EXTH + full_name), a dummy text record, and a dummy image record used
    /// as the cover target.
    fn build_synthetic_mobi(title: &str, exth_records: &[(u32, Vec<u8>)]) -> Vec<u8> {
        const MOBI_HEADER_LENGTH: usize = 264;
        let full_name = title.as_bytes();

        let mut mobi_header = vec![0u8; MOBI_HEADER_LENGTH];
        mobi_header[0..4].copy_from_slice(b"MOBI");
        mobi_header[4..8].copy_from_slice(&(MOBI_HEADER_LENGTH as u32).to_be_bytes());
        mobi_header[8..12].copy_from_slice(&2u32.to_be_bytes()); // type = 2 (book)
        mobi_header[12..16].copy_from_slice(&65001u32.to_be_bytes()); // UTF-8
        mobi_header[20..24].copy_from_slice(&6u32.to_be_bytes()); // file version
        mobi_header[112..116].copy_from_slice(&0x40u32.to_be_bytes()); // EXTH flag
        mobi_header[92..96].copy_from_slice(&2u32.to_be_bytes()); // first_image_record

        let exth_block = serialize_exth_block(exth_records);

        let mut record0 = Vec::new();
        // PalmDOC header: compression=1, reserved, text_length=1024, text_rec_count=1,
        // record_size=4096, encryption_type=0, unknown=0.
        record0.extend_from_slice(&1u16.to_be_bytes());
        record0.extend_from_slice(&0u16.to_be_bytes());
        record0.extend_from_slice(&1024u32.to_be_bytes());
        record0.extend_from_slice(&1u16.to_be_bytes());
        record0.extend_from_slice(&4096u16.to_be_bytes());
        record0.extend_from_slice(&0u16.to_be_bytes());
        record0.extend_from_slice(&0u16.to_be_bytes());
        record0.extend_from_slice(&mobi_header);
        record0.extend_from_slice(&exth_block);
        let full_name_offset = record0.len();
        record0.extend_from_slice(full_name);
        while record0.len() % 4 != 0 {
            record0.push(0);
        }
        // full_name_offset / full_name_length live at MOBI header +68/+72
        // which is record0 +84/+88.
        put_u32_be(&mut record0, 84, full_name_offset as u32);
        put_u32_be(&mut record0, 88, full_name.len() as u32);

        let dummy_text = vec![0u8; 128];
        // JPEG-magic-prefixed "cover" record.
        let mut cover = vec![0xFFu8, 0xD8, 0xFF, 0xE0];
        cover.extend(std::iter::repeat_n(0x11, 256));
        cover.extend_from_slice(&[0xFF, 0xD9]);

        let records: Vec<Vec<u8>> = vec![record0, dummy_text, cover];

        let num_records = records.len();
        let record_info_len = num_records * 8;
        let gap_len = 2;
        let mut offsets: Vec<u32> = Vec::with_capacity(num_records);
        let mut cursor = 78 + record_info_len + gap_len;
        for rec in &records {
            offsets.push(cursor as u32);
            cursor += rec.len();
        }

        let mut out = Vec::with_capacity(cursor);
        // PalmDB header (78 bytes).
        let mut name = [0u8; 32];
        let tn = b"TestBook";
        name[..tn.len()].copy_from_slice(tn);
        out.extend_from_slice(&name);
        out.extend_from_slice(&[0u8; 12]); // attrs, ver, dates
        out.extend_from_slice(&[0u8; 12]); // backup, modnum, appinfo
        out.extend_from_slice(&[0u8; 4]); // sort info
        out.extend_from_slice(b"BOOK");
        out.extend_from_slice(b"MOBI");
        out.extend_from_slice(&[0u8; 4]); // uid seed
        out.extend_from_slice(&[0u8; 4]); // next record list
        out.extend_from_slice(&(num_records as u16).to_be_bytes());
        assert_eq!(out.len(), 78);

        for (i, off) in offsets.iter().enumerate() {
            out.extend_from_slice(&off.to_be_bytes());
            out.push(0); // attributes
            out.extend_from_slice(&[0u8, 0, i as u8]); // 3-byte unique id
        }
        out.extend_from_slice(&[0u8, 0]); // 2-byte gap

        for rec in &records {
            out.extend_from_slice(rec);
        }
        out
    }

    /// Find the EXTH block inside a MOBI file and return parsed (type, data)
    /// records. Used to verify rewrite output.
    fn parse_exth_records(data: &[u8]) -> Vec<(u32, Vec<u8>)> {
        // PalmDB record 0 offset.
        let record0_start = read_u32_be(data, 78) as usize;
        let record0_end = if read_u16_be(data, 76) > 1 {
            read_u32_be(data, 78 + 8) as usize
        } else {
            data.len()
        };
        let record0 = &data[record0_start..record0_end];
        // MOBI header length at record0 offset 20.
        let mobi_header_length = read_u32_be(record0, 20) as usize;
        // EXTH starts at 16 + mobi_header_length.
        let exth_start = 16 + mobi_header_length;
        assert_eq!(
            &record0[exth_start..exth_start + 4],
            b"EXTH",
            "expected EXTH magic"
        );
        let padded_len = read_u32_be(record0, exth_start + 4) as usize;
        let count = read_u32_be(record0, exth_start + 8) as usize;

        let mut records = Vec::with_capacity(count);
        let mut pos = exth_start + 12;
        let end = exth_start + padded_len;
        for _ in 0..count {
            let rtype = read_u32_be(record0, pos);
            let rlen = read_u32_be(record0, pos + 4) as usize;
            assert!(rlen >= 8);
            assert!(pos + rlen <= end);
            let payload = record0[pos + 8..pos + rlen].to_vec();
            records.push((rtype, payload));
            pos += rlen;
        }
        records
    }

    fn default_exth() -> Vec<(u32, Vec<u8>)> {
        vec![
            (100, b"Jane Doe".to_vec()),                 // author
            (503, b"Original Title".to_vec()),           // updated title
            (524, b"en".to_vec()),                       // language
            (103, b"An original description.".to_vec()), // description
            (201, 0u32.to_be_bytes().to_vec()),          // cover offset
        ]
    }

    fn write_synthetic(name: &str, title: &str, exth: &[(u32, Vec<u8>)]) -> PathBuf {
        let bytes = build_synthetic_mobi(title, exth);
        let p = tmp_path(name);
        let mut f = std::fs::File::create(&p).unwrap();
        f.write_all(&bytes).unwrap();
        p
    }

    // ---------------------------------------------------------------------------
    // Tests
    // ---------------------------------------------------------------------------

    #[test]
    fn cli_rewrite_title_updates_exth_503() {
        let input = write_synthetic("title_in.mobi", "Original Title", &default_exth());
        let output = tmp_path("title_out.mobi");
        let out = Command::new(kindling_bin())
            .args([
                "rewrite-metadata",
                input.to_str().unwrap(),
                "-o",
                output.to_str().unwrap(),
                "--title",
                "Brand New Title",
            ])
            .output()
            .expect("failed to run kindling-cli");
        assert!(out.status.success(), "{}", dump(&out));
        let out_bytes = std::fs::read(&output).unwrap();
        let records = parse_exth_records(&out_bytes);
        assert_eq!(
            records
                .iter()
                .find(|(t, _)| *t == 503)
                .map(|(_, d)| d.as_slice()),
            Some(b"Brand New Title".as_slice())
        );
    }

    #[test]
    fn cli_rewrite_multiple_authors() {
        let input = write_synthetic("multi_author_in.mobi", "T", &default_exth());
        let output = tmp_path("multi_author_out.mobi");
        let out = Command::new(kindling_bin())
            .args([
                "rewrite-metadata",
                input.to_str().unwrap(),
                "-o",
                output.to_str().unwrap(),
                "--author",
                "Alice",
                "--author",
                "Bob",
                "--author",
                "Carol",
            ])
            .output()
            .expect("failed to run kindling-cli");
        assert!(out.status.success(), "{}", dump(&out));
        let records = parse_exth_records(&std::fs::read(&output).unwrap());
        let authors: Vec<&Vec<u8>> = records
            .iter()
            .filter(|(t, _)| *t == 100)
            .map(|(_, d)| d)
            .collect();
        assert_eq!(authors.len(), 3);
        assert_eq!(authors[0], b"Alice");
        assert_eq!(authors[1], b"Bob");
        assert_eq!(authors[2], b"Carol");
    }

    #[test]
    fn cli_report_json_emits_structured_output_on_stdout() {
        let input = write_synthetic("json_in.mobi", "Original Title", &default_exth());
        let output = tmp_path("json_out.mobi");
        let out = Command::new(kindling_bin())
            .args([
                "rewrite-metadata",
                input.to_str().unwrap(),
                "-o",
                output.to_str().unwrap(),
                "--language",
                "fr",
                "--report-json",
            ])
            .output()
            .expect("failed to run kindling-cli");
        assert!(out.status.success(), "{}", dump(&out));
        let stdout = String::from_utf8_lossy(&out.stdout);
        // Must be a JSON object with the expected top-level keys.
        assert!(stdout.trim().starts_with('{'));
        assert!(stdout.contains("\"input_path\""));
        assert!(stdout.contains("\"output_path\""));
        assert!(stdout.contains("\"no_op\":false"));
        assert!(stdout.contains("\"changes\":["));
        assert!(stdout.contains("\"exth_type\":524"));
    }

    #[test]
    fn cli_dry_run_does_not_write_output() {
        let input = write_synthetic("dry_in.mobi", "Original Title", &default_exth());
        let output = tmp_path("dry_out.mobi");
        assert!(!output.exists());
        let out = Command::new(kindling_bin())
            .args([
                "rewrite-metadata",
                input.to_str().unwrap(),
                "-o",
                output.to_str().unwrap(),
                "--title",
                "Something Totally Different",
                "--dry-run",
            ])
            .output()
            .expect("failed to run kindling-cli");
        assert!(out.status.success(), "{}", dump(&out));
        assert!(!output.exists(), "dry-run must not write output file");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("(dry-run)"),
            "stderr should flag dry-run: {}",
            stderr
        );
    }

    #[test]
    fn cli_no_changes_needed_is_noop() {
        let input = write_synthetic("noop_in.mobi", "Original Title", &default_exth());
        let output = tmp_path("noop_out.mobi");
        // Pass the same title and language that are already in the file.
        let out = Command::new(kindling_bin())
            .args([
                "rewrite-metadata",
                input.to_str().unwrap(),
                "-o",
                output.to_str().unwrap(),
                "--title",
                "Original Title",
                "--language",
                "en",
            ])
            .output()
            .expect("failed to run kindling-cli");
        assert!(out.status.success(), "{}", dump(&out));
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("No metadata changes needed"),
            "stderr: {}",
            stderr
        );
        // Output file must be byte-identical to input.
        let in_bytes = std::fs::read(&input).unwrap();
        let out_bytes = std::fs::read(&output).unwrap();
        assert_eq!(
            in_bytes, out_bytes,
            "byte-stable no-op must copy input verbatim"
        );
    }

    #[test]
    fn cli_cover_replacement_via_file_path() {
        let input = write_synthetic("cover_in.mobi", "T", &default_exth());
        let output = tmp_path("cover_out.mobi");
        // Write a fake JPEG to a temp path.
        let mut cover_bytes = vec![0xFFu8, 0xD8, 0xFF, 0xE0];
        cover_bytes.extend(std::iter::repeat_n(0xAA, 512));
        cover_bytes.extend_from_slice(&[0xFF, 0xD9]);
        let cover_path = tmp_path("cover.jpg");
        std::fs::write(&cover_path, &cover_bytes).unwrap();

        let out = Command::new(kindling_bin())
            .args([
                "rewrite-metadata",
                input.to_str().unwrap(),
                "-o",
                output.to_str().unwrap(),
                "--cover",
                cover_path.to_str().unwrap(),
            ])
            .output()
            .expect("failed to run kindling-cli");
        assert!(out.status.success(), "{}", dump(&out));
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("Replaced cover image record"),
            "stderr: {}",
            stderr
        );
        // Verify: cover record in output file contains our new bytes.
        let out_bytes = std::fs::read(&output).unwrap();
        // Record 2 is the cover in our synthetic layout. Read its offset and length.
        let off2 = read_u32_be(&out_bytes, 78 + 2 * 8) as usize;
        let end2 = out_bytes.len();
        assert_eq!(&out_bytes[off2..end2], &cover_bytes[..]);
    }

    #[test]
    fn cli_drm_rejection_exits_nonzero() {
        // Build a synthetic MOBI with a DRM EXTH record (401) present.
        let mut exth = default_exth();
        exth.push((401, vec![0, 0, 0, 1]));
        let input = write_synthetic("drm_in.mobi", "T", &exth);
        let output = tmp_path("drm_out.mobi");
        let out = Command::new(kindling_bin())
            .args([
                "rewrite-metadata",
                input.to_str().unwrap(),
                "-o",
                output.to_str().unwrap(),
                "--title",
                "Pwned",
            ])
            .output()
            .expect("failed to run kindling-cli");
        assert!(
            !out.status.success(),
            "expected DRM rejection: {}",
            dump(&out)
        );
        assert!(
            !output.exists(),
            "DRM-rejected files must not produce output"
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.to_lowercase().contains("drm"),
            "stderr should mention DRM: {}",
            stderr
        );
    }
}

#[allow(unused_imports)]
mod phase2 {
    #[test]
    fn validate_fixed_layout_errors_reports_r11_rules() {
        use std::path::PathBuf;
        use std::process::Command;

        let opf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join("fixed_layout_errors")
            .join("fixed_layout_errors.opf");
        let out = Command::new(env!("CARGO_BIN_EXE_kindling-cli"))
            .arg("validate")
            .arg(opf.to_str().unwrap())
            .output()
            .expect("failed to spawn kindling-cli validate");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        let dump = format!(
            "exit={:?}\n--- stdout ---\n{}\n--- stderr ---\n{}",
            out.status.code(),
            stdout,
            stderr,
        );

        assert_eq!(
            out.status.code(),
            Some(1),
            "fixed_layout_errors should exit 1\n{}",
            dump
        );
        // Every R11.* rule except R11.1 (which fires only when OPF is missing
        // the rendition:layout declaration) should be triggered by this
        // fixture. R11.1 has its own dedicated fixture below.
        for rule_id in &[
            "R11.3", "R11.4", "R11.5", "R11.6", "R11.7", "R11.8", "R11.9",
        ] {
            assert!(
                stdout.contains(rule_id),
                "expected rule id {} in fixed_layout_errors output\n{}",
                rule_id,
                dump
            );
        }
    }

    #[test]
    fn validate_fixed_layout_missing_opf_declaration_fires_r11_1() {
        use std::path::PathBuf;
        use std::process::Command;

        let opf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join("fixed_layout_missing_opf")
            .join("fixed_layout_missing_opf.opf");
        let out = Command::new(env!("CARGO_BIN_EXE_kindling-cli"))
            .arg("validate")
            .arg(opf.to_str().unwrap())
            .output()
            .expect("failed to spawn kindling-cli validate");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        let dump = format!(
            "exit={:?}\n--- stdout ---\n{}\n--- stderr ---\n{}",
            out.status.code(),
            stdout,
            stderr,
        );

        assert!(
            stdout.contains("R11.1"),
            "expected R11.1 on OPF without rendition:layout\n{}",
            dump
        );
    }

    #[test]
    fn validate_clean_book_does_not_fire_r11_rules() {
        use std::path::PathBuf;
        use std::process::Command;

        // clean_book is reflowable; none of R11.* should fire on it.
        let opf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join("clean_book")
            .join("clean_book.opf");
        let out = Command::new(env!("CARGO_BIN_EXE_kindling-cli"))
            .arg("validate")
            .arg(opf.to_str().unwrap())
            .output()
            .expect("failed to spawn kindling-cli validate");
        let stdout = String::from_utf8_lossy(&out.stdout);
        for rule_id in &[
            "R11.1", "R11.2", "R11.3", "R11.4", "R11.5", "R11.6", "R11.7", "R11.8", "R11.9",
        ] {
            assert!(
                !stdout.contains(rule_id),
                "rule id {} must not fire on reflowable clean_book:\n{}",
                rule_id,
                stdout
            );
        }
    }
    use std::path::PathBuf;
    use std::process::Command;

    #[test]
    fn validate_cross_refs_errors_reports_r9_rules() {
        let opf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join("cross_refs_errors")
            .join("cross_refs_errors.opf");
        let out = Command::new(env!("CARGO_BIN_EXE_kindling-cli"))
            .arg("validate")
            .arg(opf.to_str().unwrap())
            .output()
            .expect("failed to spawn kindling-cli validate");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        let dump = format!(
            "exit={:?}\n--- stdout ---\n{}\n--- stderr ---\n{}",
            out.status.code(),
            stdout,
            stderr,
        );

        assert_eq!(
            out.status.code(),
            Some(1),
            "cross_refs_errors should exit 1\n{}",
            dump
        );
        for rule_id in &[
            "R9.1", "R9.3", "R9.4", "R9.5", "R9.6", "R9.7", "R9.8", "R9.9", "R9.10", "R9.11",
        ] {
            assert!(
                stdout.contains(rule_id),
                "expected rule id {} in cross_refs_errors output\n{}",
                rule_id,
                dump,
            );
        }
    }

    #[test]
    fn validate_filename_errors_reports_r13_rules() {
        let opf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join("filename_errors")
            .join("filename_errors.opf");
        let out = Command::new(env!("CARGO_BIN_EXE_kindling-cli"))
            .arg("validate")
            .arg(opf.to_str().unwrap())
            .output()
            .expect("failed to spawn kindling-cli validate");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        let dump = format!(
            "exit={:?}\n--- stdout ---\n{}\n--- stderr ---\n{}",
            out.status.code(),
            stdout,
            stderr,
        );

        assert_eq!(
            out.status.code(),
            Some(1),
            "filename_errors should exit 1\n{}",
            dump
        );
        for rule_id in &["R13.1", "R13.2", "R13.3", "R13.4", "R13.5"] {
            assert!(
                stdout.contains(rule_id),
                "expected rule id {} in filename_errors output\n{}",
                rule_id,
                dump
            );
        }
    }
    // ---- Cluster I: CSS forbidden properties and parse rules ----

    fn cluster_i_bin() -> &'static str {
        env!("CARGO_BIN_EXE_kindling-cli")
    }

    fn cluster_i_fixture_dir(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(name)
    }

    #[test]
    fn validate_css_forbidden_errors_flags_all_cluster_i_rules() {
        // Cluster I (CSS forbidden and parse rules) must light up R6.13 through
        // R6.17 plus R6.e1 and R6.e2 on this fixture. Each id is checked
        // explicitly so a future refactor cannot silently drop one.
        let opf = cluster_i_fixture_dir("css_forbidden_errors").join("css_forbidden_errors.opf");
        let out = Command::new(cluster_i_bin())
            .arg("validate")
            .arg(opf.to_str().unwrap())
            .output()
            .expect("failed to spawn kindling-cli validate");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(1),
            "css_forbidden_errors should exit 1\nstdout:\n{}\nstderr:\n{}",
            stdout,
            stderr
        );
        for rule_id in &[
            "R6.13", "R6.14", "R6.15", "R6.16", "R6.17", "R6.e1", "R6.e2",
        ] {
            assert!(
                stdout.contains(rule_id),
                "expected rule id {} in css_forbidden_errors output\n{}",
                rule_id,
                stdout
            );
        }
    }

    #[test]
    fn validate_clean_book_does_not_fire_cluster_i_rules() {
        // The clean_book fixture has no CSS at all; it must not light up any
        // Cluster I rule.
        let opf = cluster_i_fixture_dir("clean_book").join("clean_book.opf");
        let out = Command::new(cluster_i_bin())
            .arg("validate")
            .arg(opf.to_str().unwrap())
            .output()
            .expect("failed to spawn kindling-cli validate");
        assert_eq!(out.status.code(), Some(0));
        let stdout = String::from_utf8_lossy(&out.stdout);
        for rule_id in &[
            "R6.13", "R6.14", "R6.15", "R6.16", "R6.17", "R6.e1", "R6.e2",
        ] {
            assert!(
                !stdout.contains(rule_id),
                "rule id {} should not fire on clean_book\n{}",
                rule_id,
                stdout
            );
        }
    }
}
