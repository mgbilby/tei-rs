//! Standalone Schematron schemas, added with `Schema::add_schematron_file`
//! and `add_schematron_text`, produce the same messages the embedded rules
//! do, refuse what they don't support, and are skipped by `set_schematron(false)`.

use teixml::{relaxng::SchemaSyntax, Schema};

const RNG: &str = r#"<element name="list" xmlns="http://relaxng.org/ns/structure/1.0">
  <zeroOrMore><element name="item">
    <optional><attribute name="type"/></optional>
    <text/>
  </element></zeroOrMore>
</element>"#;

/// The shape of the First1K scholia rules and the PTA tei-pta.sch: a
/// closed list of allowed values, checked on an optional attribute.
const SCH: &str = r#"<schema xmlns="http://purl.oclc.org/dsdl/schematron" queryBinding="xslt2">
  <ns prefix="tei" uri="http://www.tei-c.org/ns/1.0"/>
  <pattern>
    <rule context="item">
      <let name="kinds" value="('poem', 'prose')"/>
      <assert test="@type = $kinds or not(@type)"
        >unknown type <value-of select="@type"/></assert>
      <report test="@type" role="info">item is typed</report>
    </rule>
  </pattern>
</schema>"#;

fn schema() -> Schema {
    let mut schema = Schema::from_text(RNG, "list.rng", SchemaSyntax::Xml).unwrap();
    schema.add_schematron_text(SCH, "rules.sch").unwrap();
    schema
}

#[test]
fn valid_and_invalid_documents() {
    let schema = schema();
    assert!(schema.validate_str("<list><item>x</item></list>").unwrap().is_empty());

    let diagnostics = schema
        .validate_str(r#"<list><item type="novel">x</item></list>"#)
        .unwrap();
    assert_eq!(diagnostics.len(), 2);
    let assert = diagnostics.iter().find(|d| d.is_error()).expect("the assert fails");
    assert_eq!(
        assert.message().to_string(),
        "Schematron assert failed: unknown type novel"
    );
}

#[test]
fn set_schematron_false_skips_standalone_rules_too() {
    let mut schema = schema();
    schema.set_schematron(false);
    assert!(schema
        .validate_str(r#"<list><item type="novel">x</item></list>"#)
        .unwrap()
        .is_empty());
}

#[test]
fn unsupported_query_binding_is_refused() {
    let mut schema = Schema::from_text(RNG, "list.rng", SchemaSyntax::Xml).unwrap();
    let bogus = SCH.replace("xslt2", "xslt3");
    let error = schema.add_schematron_text(&bogus, "xslt3.sch").unwrap_err();
    assert!(error.to_string().contains("queryBinding"));
    // Nothing was added: the document is still checked against RNG only.
    assert_eq!(schema.schematrons().count(), 0);
}

#[test]
fn not_a_schematron_document_is_refused() {
    let mut schema = Schema::from_text(RNG, "list.rng", SchemaSyntax::Xml).unwrap();
    assert!(schema
        .add_schematron_text(r#"<rules><pattern/></rules>"#, "rules.sch")
        .is_err());
}

#[test]
fn files_are_read_from_the_sch_directory() {
    let dir = std::env::temp_dir().join("teixml-standalone-sch");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("kinds.xml"), "<kinds><kind>poem</kind></kinds>").unwrap();
    let sch = r#"<schema xmlns="http://purl.oclc.org/dsdl/schematron" queryBinding="xslt2">
  <pattern>
    <rule context="item">
      <let name="kinds" value="doc('kinds.xml')//kind"/>
      <assert test="@type = $kinds or not(@type)">unknown type <value-of select="@type"/></assert>
    </rule>
  </pattern>
</schema>"#;
    let sch_path = dir.join("rules.sch");
    std::fs::write(&sch_path, sch).unwrap();
    let mut schema = Schema::from_text(RNG, "list.rng", SchemaSyntax::Xml).unwrap();
    schema.add_schematron_file(&sch_path).unwrap();
    assert!(schema
        .validate_str(r#"<list><item type="poem">x</item></list>"#)
        .unwrap()
        .is_empty());
    assert!(!schema
        .validate_str(r#"<list><item type="novel">x</item></list>"#)
        .unwrap()
        .is_empty());
}
