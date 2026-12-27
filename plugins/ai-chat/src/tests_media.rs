//! Unit tests for AI media codec, provider routing, request builders, and SSE extractors.

use crate::llm_sse::StreamParser;
use crate::media_api::{
    build_audio_gen_request, build_image_gen_request, parse_media_http_response, pick_media_model,
    resolve_media_provider,
};
use crate::media_codec::{
    MAX_IMAGE_B64_LEN, RawMediaPayload, base64_decode, base64_encode, extract_markdown_data_uris,
    normalize_media, parse_data_uri, sniff_image_dimensions, sniff_image_mime,
};
use crate::model::MediaKind;
use crate::providers::ProtocolDialect;

pub(super) fn minimal_png(w: u32, h: u32) -> Vec<u8> {
    let mut b = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    b.extend_from_slice(&13u32.to_be_bytes());
    b.extend_from_slice(b"IHDR");
    b.extend_from_slice(&w.to_be_bytes());
    b.extend_from_slice(&h.to_be_bytes());
    b.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
    b
}

fn minimal_gif(w: u16, h: u16) -> Vec<u8> {
    let mut b = b"GIF89a".to_vec();
    b.extend_from_slice(&w.to_le_bytes());
    b.extend_from_slice(&h.to_le_bytes());
    b
}

#[test]
fn codec_base64_sniffing_wav_wrapping_and_caps() {
    let samples: [&[u8]; 4] = [b"", b"f", b"fo", b"foobar"];
    for s in samples {
        let enc = base64_encode(s);
        assert_eq!(base64_decode(&enc).as_deref(), Some(s));
    }
    assert_eq!(
        base64_decode("Zm9v\n YmFy").as_deref(),
        Some(&b"foobar"[..])
    );
    assert!(base64_decode("bad!").is_none());

    let png = minimal_png(640, 480);
    assert_eq!(sniff_image_mime(&png, ""), "image/png");
    assert_eq!(sniff_image_dimensions(&png), Some((640, 480)));
    assert_eq!(sniff_image_mime(b"\xFF\xD8\xFF\xE0", ""), "image/jpeg");
    assert_eq!(sniff_image_mime(b"RIFF\0\0\0\0WEBP", ""), "image/webp");
    let gif = minimal_gif(320, 200);
    assert_eq!(sniff_image_mime(&gif, ""), "image/gif");
    assert_eq!(sniff_image_dimensions(&gif), Some((320, 200)));
}

#[test]
fn data_uri_markdown_wav_wrapping_and_caps() {
    let png = minimal_png(64, 64);
    let (mime, b64) = parse_data_uri("data:image/png;base64,QUJD").unwrap();
    assert_eq!(mime, "image/png");
    assert_eq!(b64, "QUJD");

    let md = format!(
        "Here it is:\n![Compass](data:image/png;base64,{})\nDone.",
        base64_encode(&png)
    );
    let (cleaned, extracted) = extract_markdown_data_uris(&md);
    assert!(!cleaned.contains("data:image/"));
    assert_eq!(extracted.len(), 1);
    assert_eq!(extracted[0].title, "Compass");

    let pcm_b64 = base64_encode(&[0u8; 8]);
    let norm_wav = normalize_media(&RawMediaPayload {
        kind: MediaKind::Audio,
        mime_type: "audio/L16;codec=pcm;rate=24000".to_owned(),
        b64: pcm_b64,
        title: "Tone".to_owned(),
    })
    .unwrap();
    assert_eq!(norm_wav.mime_type, "audio/wav");
    let wav_bytes = base64_decode(&norm_wav.b64).unwrap();
    assert_eq!(&wav_bytes[0..4], b"RIFF");
    assert_eq!(&wav_bytes[8..12], b"WAVE");
    assert_eq!(wav_bytes.len(), 52);

    let too_big = normalize_media(&RawMediaPayload {
        kind: MediaKind::Image,
        mime_type: "image/png".to_owned(),
        b64: "A".repeat(MAX_IMAGE_B64_LEN + 4),
        title: "Huge".to_owned(),
    });
    assert!(too_big.is_err());
}

#[test]
fn provider_routing_requests_and_response_parsers() {
    let slots = vec![("anthropic".to_owned(), true), ("gemini".to_owned(), true)];
    assert_eq!(
        resolve_media_provider(MediaKind::Image, "anthropic", &slots),
        Some("gemini")
    );
    assert_eq!(
        resolve_media_provider(MediaKind::Audio, "anthropic", &slots),
        Some("gemini")
    );
    assert_eq!(
        resolve_media_provider(
            MediaKind::Image,
            "anthropic",
            &[("anthropic".to_owned(), true)]
        ),
        None
    );

    let picked = pick_media_model(
        MediaKind::Image,
        "openrouter",
        "openrouter",
        "anthropic/claude-sonnet-4",
        &[],
        None,
    );
    assert_eq!(picked, "google/gemini-2.5-flash-image");

    let gpt_img = build_image_gen_request("openai", "gpt-image-1", "compass", None, 11434);
    assert!(!gpt_img.body.contains("response_format"));
    let dalle = build_image_gen_request("openai", "dall-e-3", "compass", None, 11434);
    assert!(dalle.body.contains(r#""response_format":"b64_json""#));
    let xai = build_image_gen_request("xai", "grok-2-image", "cat", None, 11434);
    assert!(xai.body.contains("b64_json"));
    let together = build_image_gen_request(
        "together",
        "black-forest-labs/FLUX.1-schnell",
        "sky",
        None,
        11434,
    );
    assert!(together.url.contains("api.together.xyz"));
    let gem_img = build_image_gen_request("gemini", "gemini-2.5-flash-image", "cat", None, 11434);
    assert!(gem_img.body.contains("responseModalities"));
    let gem_imagen =
        build_image_gen_request("gemini", "imagen-3.0-generate-002", "cat", None, 11434);
    assert!(gem_imagen.url.contains(":predict"));
    let or_img = build_image_gen_request(
        "openrouter",
        "google/gemini-2.5-flash-image",
        "cat",
        None,
        11434,
    );
    assert!(or_img.body.contains(r#""modalities":["image","text"]"#));
    let oai_tts = build_audio_gen_request("openai", "gpt-4o-mini-tts", "Hello", None, 11434);
    assert!(oai_tts.binary_response);
}

#[test]
fn response_parsers_extract_openai_imagen_and_openrouter_media() {
    let png_b64 = base64_encode(&minimal_png(16, 16));
    let oai_resp = format!(r#"{{"data":[{{"b64_json":"{png_b64}"}}]}}"#);
    assert_eq!(
        parse_media_http_response(MediaKind::Image, false, &[], &oai_resp, None, "T")
            .unwrap()
            .b64,
        png_b64
    );
    let imagen_resp = format!(
        r#"{{"predictions":[{{"bytesBase64Encoded":"{png_b64}","mimeType":"image/png"}}]}}"#
    );
    assert_eq!(
        parse_media_http_response(MediaKind::Image, false, &[], &imagen_resp, None, "T")
            .unwrap()
            .b64,
        png_b64
    );
    let url_only = r#"{"data":[{"url":"https://example.com/a.png"}]}"#;
    assert!(parse_media_http_response(MediaKind::Image, false, &[], url_only, None, "T").is_err());
    let or_audio = format!(
        r#"{{"choices":[{{"message":{{"audio":{{"data":"{png_b64}","format":"wav"}}}}}}]}}"#
    );
    assert_eq!(
        parse_media_http_response(MediaKind::Audio, false, &[], &or_audio, None, "Clip")
            .unwrap()
            .mime_type,
        "audio/wav"
    );
}

#[test]
fn sse_extracts_inline_gemini_openrouter_and_openai_audio() {
    let png_b64 = base64_encode(&minimal_png(32, 32));
    let mut gem = StreamParser::new(ProtocolDialect::Gemini);
    let gem_ev = format!(
        "data: {{\"candidates\":[{{\"content\":{{\"parts\":[{{\"inlineData\":{{\"mimeType\":\"image/png\",\"data\":\"{png_b64}\"}}}},{{\"inlineData\":{{\"mimeType\":\"audio/L16;rate=24000\",\"data\":\"AAAA\"}}}}]}}}}]}}\n"
    );
    let _ = gem.feed_chunk(&gem_ev);
    let gres = gem.finish(200, None);
    assert_eq!(gres.media.len(), 2);
    assert_eq!(gres.media[0].kind, MediaKind::Image);
    assert_eq!(gres.media[1].kind, MediaKind::Audio);

    let mut or = StreamParser::new(ProtocolDialect::OpenAi);
    let or_ev = format!(
        "data: {{\"choices\":[{{\"delta\":{{\"images\":[{{\"image_url\":{{\"url\":\"data:image/png;base64,{png_b64}\"}}}}]}}}}]}}\n"
    );
    let _ = or.feed_chunk(&or_ev);
    assert_eq!(or.finish(200, None).media.len(), 1);

    let mut oai = StreamParser::new(ProtocolDialect::OpenAi);
    let _ = oai.feed_chunk(
        "data: {\"choices\":[{\"delta\":{\"audio\":{\"data\":\"AA\",\"transcript\":\"Hi \"}}}]}\n",
    );
    let _ = oai.feed_chunk(
        "data: {\"choices\":[{\"delta\":{\"audio\":{\"data\":\"BB\",\"transcript\":\"there\"}}}]}\n",
    );
    let ores = oai.finish(200, None);
    assert_eq!(ores.text, "Hi there");
    assert_eq!(ores.media.len(), 1);
    assert_eq!(ores.media[0].b64, "AABB");
}
