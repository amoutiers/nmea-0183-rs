#![cfg(feature = "abm")]
use nmea_0183_rs::ais::sentences::{Abm, AisSentence};
use nmea_0183_rs::parse_frame;

#[test]
fn abm_values() {
    let frame = parse_frame("!AIABM,26,2,1,3381581370,3,8,177KQJ5000G?tO`K>RA1wUbN0TKH,0*02")
        .expect("valid");
    let abm = Abm::parse(&frame.fields);

    assert_eq!(abm.num_frags, Some(26));
    assert_eq!(abm.frag_num, Some(2));
    assert_eq!(abm.msg_id, Some(1));
    assert_eq!(abm.mmsi.as_deref(), Some("3381581370"));
    assert_eq!(abm.channel, Some('3'));
    assert_eq!(abm.vdl_msg_num, Some(8));
    assert_eq!(abm.payload.as_deref(), Some("177KQJ5000G?tO`K>RA1wUbN0TKH"));
    assert_eq!(abm.fill_bits, Some(0));
}

#[test]
fn decode_encode() {
    let frame = parse_frame("!AIABM,26,2,1,3381581370,3,8,177KQJ5000G?tO`K>RA1wUbN0TKH,0*02")
        .expect("valid");
    let abm = Abm::parse(&frame.fields);
    let sentence2 = abm.to_sentence("AI").expect("encode");
    assert!(sentence2.starts_with("!AIABM,"));
    let frame2 = parse_frame(sentence2.trim()).expect("re-parse");
    let abm2 = Abm::parse(&frame2.fields);
    assert_eq!(abm, abm2);
}

#[test]
fn dispatch() {
    let frame = parse_frame("!AIABM,26,2,1,3381581370,3,8,177KQJ5000G?tO`K>RA1wUbN0TKH,0*02")
        .expect("valid");
    assert!(matches!(AisSentence::parse(&frame), AisSentence::Abm(_)));
}

#[test]
fn dispatch_rejects_dollar_prefixed_abm() {
    let frame = nmea_0183_rs::NmeaFrame {
        prefix: '$',
        talker: "AI",
        sentence_type: "ABM",
        fields: vec![],
        tag_block: None,
    };
    assert!(matches!(
        AisSentence::parse(&frame),
        AisSentence::Unknown { .. }
    ));
}

#[test]
fn roundtrip() {
    let original = Abm {
        num_frags: Some(1),
        frag_num: Some(1),
        msg_id: Some(0),
        mmsi: Some("123456789".to_string()),
        channel: Some('1'),
        vdl_msg_num: Some(6),
        payload: Some("testpayload".to_string()),
        fill_bits: Some(0),
    };
    let sentence = original.to_sentence("AI").expect("encode");
    let frame = parse_frame(sentence.trim()).expect("re-parse");
    let parsed = Abm::parse(&frame.fields);
    assert_eq!(original, parsed);
}

#[test]
fn abm_default_and_strict_encoding() {
    super::bounded::run_bounded("abm::abm_default_and_strict_encoding", || {
        use nmea_0183_rs::{ComplianceError, StrictEncodeError, parse_frame_strict};
        let value = Abm::default();
        let line = value.to_sentence_strict("AI").expect("strict envelope");
        assert!(parse_frame_strict(&line).is_ok());
        let sentence = AisSentence::parse(&parse_frame(&line).expect("frame"));
        assert_eq!(
            sentence.to_sentence_strict("AI").expect("enum encode"),
            line
        );
        assert_eq!(sentence.to_sentence("AI").expect("compatible enum"), line);
        assert!(matches!(
            sentence.to_sentence_strict("ai"),
            Err(StrictEncodeError::Compliance(
                ComplianceError::InvalidAddressCharacter('a')
            ))
        ));
    });
}

#[test]
fn parser_is_infallible_and_lenient() {
    let empty: Abm = Abm::parse(&[]);
    assert_eq!(empty, Abm::default());
    let malformed: Abm = Abm::parse(&["bad"]);
    assert_eq!(malformed, Abm::default());
}

#[test]
fn unknown_preserves_its_owned_envelope() {
    super::bounded::run_bounded("abm::unknown_preserves_its_owned_envelope", || {
        for input in [
            "!AIXYZ,1,,",
            "$GPXYZ,1,,",
            "$PTEST,1,,",
            "\\s:receiver\\!AIXYZ,1,,",
            "\\\\!AIXYZ,1,,",
        ] {
            let value = {
                let owned = input.to_owned();
                AisSentence::parse(&parse_frame(&owned).expect("frame"))
            };
            let line = value.to_sentence("ignored").expect("unknown encode");
            assert_eq!(
                parse_frame(&line).expect("reparse"),
                parse_frame(input).expect("original")
            );
            assert_eq!(
                value.to_sentence_strict("ignored").expect("strict unknown"),
                line
            );
        }
        let value = AisSentence::parse(&parse_frame("!aiXYZ,1").expect("compatible"));
        assert!(value.to_sentence("AI").is_ok());
        assert!(matches!(
            value.to_sentence_strict("AI"),
            Err(nmea_0183_rs::StrictEncodeError::Compliance(_))
        ));
    });
}

#[test]
fn unknown_rejects_invalid_tag() {
    let value = AisSentence::Unknown {
        prefix: '!',
        talker: "AI".to_owned(),
        sentence_type: "XYZ".to_owned(),
        fields: vec!["1".to_owned()],
        tag_block: Some("s:bad*tag".to_owned()),
    };
    assert_eq!(
        value.to_sentence("ignored"),
        Err(nmea_0183_rs::EncodeError::InvalidTagBlockCharacter('*'))
    );
}

#[test]
fn audit_channel_requires_exactly_one_character() {
    for (channel, expected) in [
        ("", None),
        ("12", None),
        ("AB", None),
        ("é1", None),
        ("1", Some('1')),
        ("3", Some('3')),
        ("A", Some('A')),
    ] {
        let value = Abm::parse(&["1", "1", "0", "123456789", channel, "6", "payload", "0"]);
        assert_eq!(value.channel, expected, "channel {channel:?}");
        assert_eq!(value.vdl_msg_num, Some(6));
        let encoded = value.to_sentence("AI").expect("encode");
        let frame = parse_frame(&encoded).expect("frame");
        assert_eq!(Abm::parse(&frame.fields), value);
    }
}
