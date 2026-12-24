use std::path::Path;

use tracing::warn;

/// Represents the supported file formats for some applications.
#[derive(Clone, Debug, Default, strum_macros::Display, Eq, PartialEq)]
pub enum FileFormat {
    Cook,
    Crumb,
    Csv,
    Hc,
    Html,
    Jpg,
    Json,
    MCB,
    Md,
    MX2,
    MXP,
    MZ2,
    MealMaster,
    PaprikaRecipes,
    Png,
    Rezkonv,
    Rtk,
    Scx,
    Txt,
    Webp,
    Xml,
    Yaml,
    Zip,
    #[default]
    Unknown,
}

impl FileFormat {
    /// Returns the MIME type of the file format.
    pub const fn content_type(&self) -> &str {
        match self {
            Self::Cook | Self::Hc | Self::MXP | Self::MealMaster | Self::Rezkonv | Self::Txt => {
                "text/plain"
            }
            Self::Crumb | Self::Json => "application/json",
            Self::Csv => "text/csv",
            Self::Html => "text/html",
            Self::Jpg => "image/jpeg",
            Self::MCB | Self::MX2 | Self::MZ2 | Self::Rtk | Self::Scx => "application/octet-stream",
            Self::Md => "text/markdown",
            Self::PaprikaRecipes | Self::Zip => "application/zip",
            Self::Png => "image/png",
            Self::Webp => "image/webp",
            Self::Xml => "application/xml",
            Self::Yaml => "application/yaml",
            Self::Unknown => "",
        }
    }

    /// Determines the file format based on the file extension.
    ///
    /// This function analyzes the given filename and returns the corresponding
    /// `FileFormat` variant based on the file extension. The comparison is
    /// case-insensitive.
    pub fn from_filename(filename: &str) -> Self {
        let filename_lower = filename.to_lowercase();
        let ext = Path::new(&filename_lower)
            .extension()
            .and_then(|s| s.to_str())
            .or_else(|| {
                filename_lower
                    .strip_prefix('.')
                    .filter(|s| !s.is_empty() && !s.contains('.'))
            })
            .unwrap_or_default();

        match ext {
            "cook" => Self::Cook,
            "crumb" => Self::Crumb,
            "csv" => Self::Csv,
            "hc" => Self::Hc,
            "html" => Self::Html,
            "jpg" | "jpeg" => Self::Jpg,
            "json" => Self::Json,
            "mcb" => Self::MCB,
            "md" => Self::Md,
            "mx2" => Self::MX2,
            "mxp" => Self::MXP,
            "mz2" => Self::MZ2,
            "mm" | "mmf" => Self::MealMaster,
            "paprikarecipes" => Self::PaprikaRecipes,
            "png" => Self::Png,
            "rtk" => Self::Rtk,
            "rzk" | "rk" => Self::Rezkonv,
            "scx" => Self::Scx,
            "txt" => Self::Txt,
            "webp" => Self::Webp,
            "xml" => Self::Xml,
            "yml" | "yaml" => Self::Yaml,
            "zip" => Self::Zip,
            _ => {
                warn!("File '{filename}' has an unknown file format: {ext}");
                Self::Unknown
            }
        }
    }

    /// Gets the list of supported file extensions.
    pub const fn extensions<'a>() -> &'a [&'a str] {
        &[
            ".cook",
            ".crumb",
            ".csv",
            ".hc",
            ".html",
            // Omit: jpg,png - apps usually don't export recipes as jpg
            ".json",
            ".mcb",
            ".md",
            ".mx2",
            ".mxp",
            ".mz2",
            ".mm",
            ".mmf",
            ".paprikarecipes",
            ".rk",
            ".rtk",
            ".rzk",
            ".scx",
            ".txt",
            ".xml",
            ".yml",
            ".yaml",
            ".zip",
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod from_filename {
        use super::*;

        fn assert_formats(cases: &[(&str, FileFormat)]) {
            for (filename, expected) in cases {
                pretty_assertions::assert_eq!(
                    &FileFormat::from_filename(filename),
                    expected,
                    "unexpected format for filename {filename:?}"
                );
            }
        }

        #[test]
        fn test_cook_format() {
            assert_formats(&[
                ("recipe.cook", FileFormat::Cook),
                ("config.COOK", FileFormat::Cook),
            ]);
        }

        #[test]
        fn test_crumb_format() {
            assert_formats(&[
                ("recipe.crumb", FileFormat::Crumb),
                ("data.CRUMB", FileFormat::Crumb),
            ]);
        }

        #[test]
        fn test_csv_format() {
            assert_formats(&[
                ("recipe.csv", FileFormat::Csv),
                ("data.CSV", FileFormat::Csv),
                ("config.Csv", FileFormat::Csv),
            ]);
        }

        #[test]
        fn test_hc_format() {
            assert_formats(&[("recipe.hc", FileFormat::Hc), ("data.HC", FileFormat::Hc)]);
        }

        #[test]
        fn test_html_format() {
            assert_formats(&[
                ("recipe.html", FileFormat::Html),
                ("data.HTML", FileFormat::Html),
                ("config.Html", FileFormat::Html),
            ]);
        }

        #[test]
        fn test_jpg_format() {
            assert_formats(&[("test.jpg", FileFormat::Jpg), ("data.JPG", FileFormat::Jpg)]);
        }

        #[test]
        fn test_json_format() {
            assert_formats(&[
                ("recipe.json", FileFormat::Json),
                ("data.JSON", FileFormat::Json),
                ("config.Json", FileFormat::Json),
            ]);
        }

        #[test]
        fn test_mcb_format() {
            assert_formats(&[
                ("recipe.mcb", FileFormat::MCB),
                ("data.MCB", FileFormat::MCB),
                ("file.Mcb", FileFormat::MCB),
            ]);
        }

        #[test]
        fn test_md_format() {
            assert_formats(&[("recipe.md", FileFormat::Md), ("data.MD", FileFormat::Md)]);
        }

        #[test]
        fn test_mx2_format() {
            assert_formats(&[
                ("recipe.mx2", FileFormat::MX2),
                ("data.MX2", FileFormat::MX2),
                ("file.Mx2", FileFormat::MX2),
            ]);
        }

        #[test]
        fn test_mxp_format() {
            assert_formats(&[
                ("recipe.mxp", FileFormat::MXP),
                ("data.MXP", FileFormat::MXP),
                ("file.Mxp", FileFormat::MXP),
            ]);
        }

        #[test]
        fn test_mz2_format() {
            assert_formats(&[
                ("recipe.mz2", FileFormat::MZ2),
                ("data.MZ2", FileFormat::MZ2),
                ("file.Mz2", FileFormat::MZ2),
            ]);
        }

        #[test]
        fn test_meal_master_format() {
            assert_formats(&[
                ("recipe.mm", FileFormat::MealMaster),
                ("data.MM", FileFormat::MealMaster),
                ("file.mmf", FileFormat::MealMaster),
                ("recipe.MMF", FileFormat::MealMaster),
                ("data.Mm", FileFormat::MealMaster),
                ("file.Mmf", FileFormat::MealMaster),
            ]);
        }

        #[test]
        fn test_png_format() {
            assert_formats(&[("test.png", FileFormat::Png), ("data.PnG", FileFormat::Png)]);
        }

        #[test]
        fn test_rezkonv_format() {
            assert_formats(&[
                ("recipe.rzk", FileFormat::Rezkonv),
                ("data.RZK", FileFormat::Rezkonv),
                ("file.rk", FileFormat::Rezkonv),
                ("recipe.RK", FileFormat::Rezkonv),
                ("data.Rzk", FileFormat::Rezkonv),
                ("file.Rk", FileFormat::Rezkonv),
            ]);
        }

        #[test]
        fn test_rtk_format() {
            assert_formats(&[
                ("recipe.rtk", FileFormat::Rtk),
                ("data.RTk", FileFormat::Rtk),
            ]);
        }

        #[test]
        fn test_scx_format() {
            assert_formats(&[
                ("recipe.scx", FileFormat::Scx),
                ("data.ScX", FileFormat::Scx),
            ]);
        }

        #[test]
        fn test_txt_format() {
            assert_formats(&[
                ("recipe.txt", FileFormat::Txt),
                ("data.TXT", FileFormat::Txt),
                ("file.Txt", FileFormat::Txt),
            ]);
        }

        #[test]
        fn test_xml_format() {
            assert_formats(&[
                ("recipe.xml", FileFormat::Xml),
                ("data.XML", FileFormat::Xml),
                ("file.Xml", FileFormat::Xml),
            ]);
        }

        #[test]
        fn test_yaml_format() {
            assert_formats(&[
                ("recipe.yml", FileFormat::Yaml),
                ("recipe.YAML", FileFormat::Yaml),
            ]);
        }

        #[test]
        fn test_unknown_formats() {
            assert_formats(&[
                ("recipe.pdf", FileFormat::Unknown),
                ("data.doc", FileFormat::Unknown),
                ("file.xyz", FileFormat::Unknown),
                ("unknown.abc", FileFormat::Unknown),
            ]);
        }

        #[test]
        fn test_edge_cases() {
            assert_formats(&[
                // No extension
                ("recipe", FileFormat::Unknown),
                ("no_extension", FileFormat::Unknown),
                // Empty filename
                ("", FileFormat::Unknown),
                // Only extension
                (".json", FileFormat::Json),
                (".xml", FileFormat::Xml),
                (".unknown", FileFormat::Unknown),
                // Multiple dots
                ("recipe.backup.json", FileFormat::Json),
                ("data.old.xml", FileFormat::Xml),
                ("file.v1.2.mcb", FileFormat::MCB),
                // Dot at the end
                ("recipe.", FileFormat::Unknown),
            ]);
        }

        #[test]
        fn test_paths_with_directories() {
            assert_formats(&[
                ("/path/to/recipe.json", FileFormat::Json),
                ("../recipes/data.xml", FileFormat::Xml),
                ("./local/file.mcb", FileFormat::MCB),
                ("C:\\Users\\recipes\\meal.mm", FileFormat::MealMaster),
                ("~/documents/recipe.mxp", FileFormat::MXP),
            ]);
        }

        #[test]
        fn test_case_insensitive_matching() {
            assert_formats(&[
                ("recipe.JSON", FileFormat::Json),
                ("recipe.Json", FileFormat::Json),
                ("recipe.jSoN", FileFormat::Json),
                ("data.XML", FileFormat::Xml),
                ("data.Xml", FileFormat::Xml),
                ("data.xMl", FileFormat::Xml),
                ("file.TXT", FileFormat::Txt),
                ("file.Txt", FileFormat::Txt),
                ("file.tXt", FileFormat::Txt),
            ]);
        }

        #[test]
        fn test_special_characters() {
            assert_formats(&[
                ("recipe with spaces.json", FileFormat::Json),
                ("recipe-with-dashes.xml", FileFormat::Xml),
                ("recipe_with_underscores.txt", FileFormat::Txt),
                ("recipe@symbol.mcb", FileFormat::MCB),
                ("recipe#hash.mx2", FileFormat::MX2),
            ]);
        }

        #[test]
        fn test_unicode_filenames() {
            assert_formats(&[
                ("recette.json", FileFormat::Json),
                ("レシピ.xml", FileFormat::Xml),
                ("рецепт.txt", FileFormat::Txt),
                ("食谱.mcb", FileFormat::MCB),
            ]);
        }

        #[test]
        fn test_zip_filenames() {
            assert_formats(&[("recipya.zip", FileFormat::Zip)]);
        }
    }

    mod content_type {
        use super::*;

        #[test]
        fn test_all_variants_have_expected_content_type() {
            let cases = [
                (FileFormat::Cook, "text/plain"),
                (FileFormat::Csv, "text/csv"),
                (FileFormat::Hc, "text/plain"),
                (FileFormat::Html, "text/html"),
                (FileFormat::Jpg, "image/jpeg"),
                (FileFormat::Json, "application/json"),
                (FileFormat::MCB, "application/octet-stream"),
                (FileFormat::Md, "text/markdown"),
                (FileFormat::MX2, "application/octet-stream"),
                (FileFormat::MXP, "text/plain"),
                (FileFormat::MZ2, "application/octet-stream"),
                (FileFormat::MealMaster, "text/plain"),
                (FileFormat::Png, "image/png"),
                (FileFormat::Rezkonv, "text/plain"),
                (FileFormat::Rtk, "application/octet-stream"),
                (FileFormat::Scx, "application/octet-stream"),
                (FileFormat::Txt, "text/plain"),
                (FileFormat::Xml, "application/xml"),
                (FileFormat::Yaml, "application/yaml"),
                (FileFormat::Zip, "application/zip"),
                (FileFormat::Unknown, ""),
            ];

            for (variant, expected) in cases {
                pretty_assertions::assert_eq!(variant.content_type(), expected);
            }
        }

        #[test]
        fn test_extensions_align_with_from_filename() {
            for ext in FileFormat::extensions() {
                let sample = format!("sample{ext}");

                pretty_assertions::assert_ne!(
                    FileFormat::from_filename(&sample),
                    FileFormat::Unknown,
                    "extension {ext} should resolve to a known FileFormat"
                );
            }
        }
    }
}
