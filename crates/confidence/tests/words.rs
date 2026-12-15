use zacess_confidence::{Word, from_alto, from_hocr, from_json, from_tsv};

#[test]
fn four_sources_share_a_word_and_box() {
    let word = Word::tesseract("A&B".into(), 93., [1., 2., 7., 4.]);
    let expected = vec![word];
    assert_eq!(from_hocr(r#"<div><span class="word ocrx_word" title="bbox 1 2 8 6; x_wconf 93"><b>A</b>&amp;B</span></div>"#).unwrap(),expected);
    assert_eq!(from_alto(r#"<alto xmlns="urn:test"><String WC="0.93" HPOS="1" VPOS="2" WIDTH="7" HEIGHT="4" CONTENT="A&amp;B"/></alto>"#).unwrap(),expected);
    assert_eq!(
        from_tsv("5\t1\t1\t1\t1\t1\t1\t2\t7\t4\t93\tA&B").unwrap(),
        expected
    );
    assert_eq!(
        from_json(&serde_json::to_string(&expected).unwrap()).unwrap(),
        expected
    );
}
#[test]
fn missing_scores_and_invalid_positions_are_errors() {
    assert!(from_hocr("<span class='ocrx_word' title='bbox 1 2 3 4'>a</span>").is_err());
    assert!(from_alto("<String/>").is_err());
    assert!(from_tsv("5\t1").is_err());
    assert!(
        from_json(r#"[{"text":"2","confidence":91,"left":0,"top":0,"width":5,"height":4}]"#)
            .is_err()
    );
    assert!(from_hocr("<span class='ocr_word' title='bbox 5 2 1 3; x_wconf 90'>v</span>").is_err());
}
#[test]
fn engine_sentinels_cannot_look_confident() {
    for score in [-1., f32::NAN] {
        assert_eq!(Word::tesseract("x".into(), score, [0.; 4]).confidence, 0.);
    }
}
