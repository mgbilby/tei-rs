//! Schematron schemas a document declares in a `<?xml-model?>` processing
//! instruction: read by `store::declared_schematrons`, resolved by
//! `store::schematron_for_document`, and checked with
//! `StandaloneSchematron` — the library layer behind tei-rs's checking of
//! declared rules, as the Homer Multitext editions declare theirs.

use teixml::{SchemaStore, StandaloneSchematron};

const RNG: &str = r#"<element name="list" xmlns="http://relaxng.org/ns/structure/1.0">
  <zeroOrMore><element name="item"><text/></element></zeroOrMore>
</element>"#;

const SCH: &str = r#"<schema xmlns="http://purl.oclc.org/dsdl/schematron" queryBinding="xslt2">
  <pattern>
    <rule context="item">
      <assert test="@type = ('poem', 'prose') or not(@type)"
        >unknown type <value-of select="@type"/></assert>
    </rule>
  </pattern>
</schema>"#;

const DOC: &str = r#"<?xml version="1.0"?>
<?xml-model href="list.rng" schematypens="http://relaxng.org/ns/structure/1.0"?>
<?xml-model href="rules.sch" schematypens="http://purl.oclc.org/dsdl/schematron"?>
<list><item type="novel">x</item></list>"#;

/// A fresh directory per test: the tests run in parallel and would
/// otherwise read a file another one is halfway through rewriting.
fn setup(case: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("teixml-declared-sch-{case}"));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("list.rng"), RNG).unwrap();
    std::fs::write(dir.join("rules.sch"), SCH).unwrap();
    std::fs::write(dir.join("manifest.json"), r#"{"schemas": []}"#).unwrap();
    std::fs::write(dir.join("doc.xml"), DOC).unwrap();
    dir
}

#[test]
fn declared_schematron_hrefs_are_read() {
    assert_eq!(
        teixml::store::declared_schematrons(DOC),
        ["rules.sch"]
    );
    // The RELAX NG declaration is not one of them.
    assert_eq!(
        teixml::store::declared_schemas(DOC),
        ["list.rng"]
    );
    // A declaration without schematypens counts when its href ends in .sch.
    let unlabeled = DOC.replace(
        "schematypens=\"http://purl.oclc.org/dsdl/schematron\"",
        "",
    );
    assert_eq!(
        teixml::store::declared_schematrons(&unlabeled),
        ["rules.sch"]
    );
}

#[test]
fn declared_schematron_is_resolved_beside_the_document() {
    let dir = setup("resolved");
    let store = SchemaStore::open(&dir).unwrap();
    let resolved = teixml::store::schematron_for_document(
        DOC,
        &dir.join("doc.xml"),
        &store,
    )
    .unwrap();
    assert_eq!(resolved, Some(dir.join("rules.sch")));
}

#[test]
fn missing_declaration_is_none() {
    let dir = setup("missing");
    let store = SchemaStore::open(&dir).unwrap();
    let xml = "<list><item>x</item></list>";
    assert_eq!(
        teixml::store::schematron_for_document(xml, &dir.join("doc.xml"), &store).unwrap(),
        None
    );
}

#[test]
fn undownloadable_url_is_an_error_that_names_add() {
    let dir = setup("url");
    let store = SchemaStore::open(&dir).unwrap();
    let xml = DOC.replace("rules.sch", "https://example.org/rules.sch");
    let error = teixml::store::schematron_for_document(
        &xml,
        &dir.join("doc.xml"),
        &store,
    )
    .unwrap_err();
    assert!(error.to_string().contains("schemas add"), "{error}");
}

#[test]
fn declared_rules_are_checked_and_count_toward_validity() {
    let dir = setup("checked");
    let rules_path = dir.join("rules.sch");
    let rules = StandaloneSchematron::from_file(&rules_path, None).unwrap();
    assert_eq!(rules.rules().test_count(), 1);
    assert!(rules.rules().unsupported().is_empty());

    let ok = rules.check(
        r#"<list><item type="poem">x</item></list>"#,
        Some(&dir.join("ok.xml")),
    )
    .unwrap();
    assert!(ok.is_empty());

    let bad = rules.check(DOC, Some(&dir.join("doc.xml"))).unwrap();
    assert_eq!(bad.len(), 1);
    assert!(bad[0].is_error());
    assert_eq!(
        bad[0].message().to_string(),
        "Schematron assert failed: unknown type novel"
    );
    // Positions come from the document text.
    assert!(bad[0].position.is_some());
}
