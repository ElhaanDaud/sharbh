use srx_kit::{I18nCatalog, LocaleTag, TranslationPack};

#[test]
fn i18n_locale_fallback_chain_formatting_and_missing_counter() {
    assert!(LocaleTag::parse("en\n").is_err());
    assert!(LocaleTag::parse("invalid_locale").is_err());
    assert!(LocaleTag::parse("1").is_err());

    let fr = LocaleTag::parse("fr").unwrap_or_else(|e| panic!("fr: {e}"));
    let fr_ca = LocaleTag::parse("fr-ca").unwrap_or_else(|e| panic!("fr-ca: {e}"));
    assert_eq!(fr_ca.as_str(), "fr-CA");
    assert_eq!(fr_ca.language(), "fr");

    let fr_pack = TranslationPack::from_kv_text(
        fr,
        "# Base French\nworkbench.explorer = Explorateur\nworkbench.search = Rechercher\n",
    )
    .unwrap_or_else(|e| panic!("fr pack: {e}"));
    let fr_ca_pack = TranslationPack::from_kv_text(fr_ca.clone(), "workbench.search = Chercher\n")
        .unwrap_or_else(|e| panic!("fr-ca pack: {e}"));

    let mut catalog = I18nCatalog::new();
    catalog
        .register_pack(fr_pack)
        .unwrap_or_else(|e| panic!("reg fr: {e}"));
    catalog
        .register_pack(fr_ca_pack)
        .unwrap_or_else(|e| panic!("reg fr-ca: {e}"));
    catalog.set_active_locale(fr_ca);

    // Region override -> base lang -> core English -> raw key
    assert_eq!(catalog.t("workbench.search"), "Chercher");
    assert_eq!(catalog.t("workbench.explorer"), "Explorateur");
    assert_eq!(catalog.t("workbench.settings"), "Settings");
    assert_eq!(
        catalog.t_fmt("editor.lines", &[("count", "42")]),
        "42 lines"
    );
    assert_eq!(catalog.t_tracked("nonexistent.key"), "nonexistent.key");
    assert_eq!(catalog.missing_count(), 1);
}
