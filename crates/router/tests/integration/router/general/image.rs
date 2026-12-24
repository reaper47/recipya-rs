use std::io::Cursor;

use axum_test::multipart::{MultipartForm, Part};
use image::{ImageBuffer, Rgb};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use uuid::Uuid;

use test_db::default_config;
use test_harness::{assert_must_be_logged_in, build_server_logged_in};

use crate::Result;

const BASE_URI: &str = "/upload/note-image";

fn create_form(is_add_image: bool, is_image_valid: bool) -> MultipartForm {
    let mut form = MultipartForm::new();

    if is_add_image {
        let image = Uuid::new_v4();

        if is_image_valid {
            let img: ImageBuffer<Rgb<u8>, _> = ImageBuffer::from_pixel(1, 1, Rgb([255, 0, 0]));

            let mut buf = Vec::new();
            img.write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Jpeg)
                .unwrap();

            form = form.add_part(
                "image",
                Part::bytes(buf)
                    .file_name(format!("{image}.jpg"))
                    .mime_type("image/jpeg"),
            );
        } else {
            let image = Uuid::new_v4();
            form = form.add_part(
                "image",
                Part::file_name(Part::text(image.to_string()), format!("{image}.jpg")),
            );
        }
    }

    form
}

#[tokio::test]
async fn test_must_be_logged_in_ok() -> Result<()> {
    assert_must_be_logged_in(Method::POST, BASE_URI).await
}

#[tokio::test]
async fn test_no_image_in_form_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(default_config()).await?;

    let res = server
        .post(BASE_URI)
        .multipart(create_form(false, false))
        .await;

    res.assert_status_bad_request();
    let body: Value = res.json();
    assert_eq!(body, json!({"error": "noFileGiven"}));
    Ok(())
}

#[tokio::test]
async fn test_image_type_not_supported_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(default_config()).await?;

    let res = server
        .post(BASE_URI)
        .multipart(create_form(true, false))
        .await;

    res.assert_status(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    let body: Value = res.json();
    assert_eq!(body, json!({"error": "typeNotAllowed"}));
    Ok(())
}

#[tokio::test]
async fn test_image_ok() -> Result<()> {
    let (server, _) = build_server_logged_in(default_config()).await?;

    let res = server
        .post(BASE_URI)
        .multipart(create_form(true, true))
        .await;

    res.assert_status_ok();
    Ok(())
}
