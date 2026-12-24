use std::marker::PhantomData;

use diesel::{
    Selectable,
    prelude::{Identifiable, Queryable},
};
use repository::schema;

pub trait ReportTypeId {
    /// Returns the database ID for this report type.
    fn to_id(&self) -> i16;
}

/// Marker type for digitise primary report types.
pub struct Digitise;
/// Marker type for import primary report types.
pub struct Import;
/// Marker type for website primary report types.
pub struct Website;
/// Marker type for AI secondary report types.
pub struct AI;
/// Marker type for API secondary report types.
pub struct API;
/// Marker type for raw secondary report types.
pub struct Raw;
/// Marker type for software secondary report types.
pub struct Software;

enum SecondaryInner {
    Ai,
    Api,
    Raw,
    Software,
}

enum TertiaryInner {
    //AI
    Anthropic,
    DeepSeek,
    Fireworks,
    Gemini,
    GitHubCopilot,
    LlamaCpp,
    Ollama,
    OllamaCloud,
    Omlx,
    OpenAI,
    Together,
    Xai,
    // API
    Mealie,
    Nextcloud,
    Tandoor,
    // Raw
    Json,
    // Software
    AccuChef,
    BigOven,
    ChefTap,
    ComputerCuisineDeluxe,
    CookBook,
    Cooklang,
    CookMate,
    Cookn,
    CopyMeThat,
    Crouton,
    HomeCookin,
    Kalorio,
    LeCollectionneurDeRecettes,
    MasterCook,
    MealMaster,
    MrCook,
    MyRecipeBox,
    Paprika,
    Pepperplate,
    RecipeKeeper,
    RecipeMD,
    RecipeSage,
    Recipya,
    Rezkonv,
    Saffron,
    ShopNCook,
    Umami,
}

/// A primary report type of primary report type `P`.
pub struct PrimaryReportType<P> {
    _state: PhantomData<P>,
}

impl PrimaryReportType<Digitise> {
    /// Creates a new Digitise primary report type.
    pub const fn new() -> Self {
        Self {
            _state: PhantomData,
        }
    }
}

impl Default for PrimaryReportType<Digitise> {
    fn default() -> Self {
        Self::new()
    }
}

impl PrimaryReportType<Import> {
    /// Creates a new Import primary report type.
    pub const fn new() -> Self {
        Self {
            _state: PhantomData,
        }
    }
}

impl Default for PrimaryReportType<Import> {
    fn default() -> Self {
        Self::new()
    }
}

impl PrimaryReportType<Website> {
    /// Creates a new Website primary report type.
    pub const fn new() -> Self {
        Self {
            _state: PhantomData,
        }
    }
}

impl Default for PrimaryReportType<Website> {
    fn default() -> Self {
        Self::new()
    }
}

impl ReportTypeId for PrimaryReportType<Import> {
    fn to_id(&self) -> i16 {
        1
    }
}

impl ReportTypeId for PrimaryReportType<Website> {
    fn to_id(&self) -> i16 {
        2
    }
}

impl ReportTypeId for PrimaryReportType<Digitise> {
    fn to_id(&self) -> i16 {
        3
    }
}

/// Secondary types are generic over their allowed primary types.
pub struct SecondaryReportType<Primary, Secondary> {
    inner: SecondaryInner,
    _state: PhantomData<(Primary, Secondary)>,
}

impl SecondaryReportType<Digitise, AI> {
    /// Creates a new secondary report type for an API.
    pub const fn new() -> Self {
        Self {
            inner: SecondaryInner::Ai,
            _state: PhantomData,
        }
    }
}

impl Default for SecondaryReportType<Digitise, AI> {
    fn default() -> Self {
        Self::new()
    }
}

impl SecondaryReportType<Import, API> {
    /// Creates a new secondary report type for an API.
    pub const fn new() -> Self {
        Self {
            inner: SecondaryInner::Api,
            _state: PhantomData,
        }
    }
}

impl Default for SecondaryReportType<Import, API> {
    fn default() -> Self {
        Self::new()
    }
}

impl SecondaryReportType<Import, Raw> {
    /// Creates a new secondary report type for raw data.
    pub const fn new() -> Self {
        Self {
            inner: SecondaryInner::Raw,
            _state: PhantomData,
        }
    }
}

impl SecondaryReportType<Import, Software> {
    /// Creates a new secondary report type for software.
    pub const fn new() -> Self {
        Self {
            inner: SecondaryInner::Software,
            _state: PhantomData,
        }
    }
}

impl<P, S> ReportTypeId for SecondaryReportType<P, S> {
    fn to_id(&self) -> i16 {
        match self.inner {
            SecondaryInner::Api => 1,
            SecondaryInner::Raw => 2,
            SecondaryInner::Software => 3,
            SecondaryInner::Ai => 4,
        }
    }
}

impl Default for SecondaryReportType<Import, Raw> {
    fn default() -> Self {
        Self::new()
    }
}

/// Tertiary types are generic over their allowed primary and secondary types.
pub struct TertiaryReportType<Primary, Secondary> {
    inner: TertiaryInner,
    _state: PhantomData<(Primary, Secondary)>,
}

impl TertiaryReportType<Import, API> {
    const fn new(inner: TertiaryInner) -> Self {
        Self {
            inner,
            _state: PhantomData,
        }
    }

    /// Creates a new tertiary report type for the Mealie API.
    pub const fn mealie() -> Self {
        Self::new(TertiaryInner::Mealie)
    }

    /// Creates a new tertiary report type for the Nextcloud API.
    pub const fn nextcloud() -> Self {
        Self::new(TertiaryInner::Nextcloud)
    }

    /// Creates a new tertiary report type for the Tandoor API.
    pub const fn tandoor() -> Self {
        Self::new(TertiaryInner::Tandoor)
    }
}

impl TertiaryReportType<Import, Raw> {
    const fn new(inner: TertiaryInner) -> Self {
        Self {
            inner,
            _state: PhantomData,
        }
    }

    /// Creates a new tertiary report type for the JSON file format.
    pub const fn json() -> Self {
        Self::new(TertiaryInner::Json)
    }
}

impl TertiaryReportType<Import, Software> {
    const fn new(inner: TertiaryInner) -> Self {
        Self {
            inner,
            _state: PhantomData,
        }
    }
}

impl TertiaryReportType<Digitise, AI> {
    const fn new(inner: TertiaryInner) -> Self {
        Self {
            inner,
            _state: PhantomData,
        }
    }
}

macro_rules! tertiary_report_import_software_constructor {
    ($($(#[$meta:meta])* $fn_name:ident => $variant:ident),+ $(,)?) => {
        impl TertiaryReportType<Import, Software> {
            $(
                $(#[$meta])*
                pub const fn $fn_name() -> Self {
                    Self::new(TertiaryInner::$variant)
                }
            )+
        }
    };
}

macro_rules! tertiary_report_digitise_ai_constructor {
    ($($(#[$meta:meta])* $fn_name:ident => $variant:ident),+ $(,)?) => {
        impl TertiaryReportType<Digitise, AI> {
            $(
                $(#[$meta])*
                pub const fn $fn_name() -> Self {
                    Self::new(TertiaryInner::$variant)
                }
            )+
        }
    };
}

tertiary_report_import_software_constructor! {
    /// Creates a new tertiary report type for the `AccuChef` software.
    accuchef => AccuChef,
    /// Creates a new tertiary report type for the `BigOven` software.
    bigoven => BigOven,
    /// Creates a new tertiary report type for the `ChefTap` software.
    cheftap => ChefTap,
    /// Creates a new tertiary report type for the `ComputerCuisineDeluxe` software.
    computer_cuisine_deluxe => ComputerCuisineDeluxe,
    /// Creates a new tertiary report type for the `CookBook` software.
    cookbook => CookBook,
    /// Creates a new tertiary report type for the `Cooklang` software.
    cooklang => Cooklang,
    /// Creates a new tertiary report type for the `Cookmate` software.
    cookmate => CookMate,
    /// Creates a new tertiary report type for the `Cook'n` software.
    cookn => Cookn,
    /// Creates a new tertiary report type for the `Copy Me That` software.
    copymethat => CopyMeThat,
    /// Creates a new tertiary report type for the `Crouton` software.
    crouton => Crouton,
    /// Creates a new tertiary report type for the `Home Cookin` software.
    home_cookin => HomeCookin,
    /// Creates a new tertiary report type for the `Kalorio` software.
    kalorio => Kalorio,
    /// Creates a new tertiary report type for the `Le Collectionneur de Recettes` software.
    lecollectionneurderecettes => LeCollectionneurDeRecettes,
    /// Creates a new tertiary report type for the `MasterCook` software.
    mastercook => MasterCook,
    /// Creates a new tertiary report type for the `MealMaster` software.
    mealmaster => MealMaster,
    /// Creates a new tertiary report type for the `Mr. Cook` software.
    mrcook => MrCook,
    /// Creates a new tertiary report type for the `My Recipe Box` software.
    myrecipebox => MyRecipeBox,
    /// Creates a new tertiary report type for the `Parpika` software.
    paprika => Paprika,
    /// Creates a new tertiary report type for the `Pepperplate` software.
    pepperplate => Pepperplate,
    /// Creates a new tertiary report type for the `Recipe Keeper` software.
    recipekeeper => RecipeKeeper,
    /// Creates a new tertiary report type for the `RecipeMD` software.
    recipe_md => RecipeMD,
    /// Creates a new tertiary report type for the `RecipeSage` software.
    recipe_sage => RecipeSage,
    /// Creates a new tertiary report type for the `Recipya` software.
    recipya => Recipya,
    /// Creates a new tertiary report type for the `Rezkonv` software.
    rezkonv => Rezkonv,
    /// Creates a new tertiary report type for the `Saffron` software.
    saffron => Saffron,
    /// Creates a new tertiary report type for the `ShopNCook` software.
    shopncook => ShopNCook,
    /// Creates a new tertiary report type for the `Umami` software.
    umami => Umami,
}

tertiary_report_digitise_ai_constructor! {
    /// Creates a new tertiary report type for the `Anthropic` provider.
    anthropic => Anthropic,
    /// Creates a new tertiary report type for the `DeepSeek` provider.
    deepseek => DeepSeek,
    /// Creates a new tertiary report type for the `Fireworks` provider.
    fireworks => Fireworks,
    /// Creates a new tertiary report type for the `Gemini` provider.
    gemini => Gemini,
    /// Creates a new tertiary report type for the `GitHub Copilot` provider.
    github_copilot => GitHubCopilot,
    /// Creates a new tertiary report type for the `llama.cpp` provider.
    llama_cpp => LlamaCpp,
    /// Creates a new tertiary report type for the `Ollama` provider.
    ollama => Ollama,
    /// Creates a new tertiary report type for the `Ollama Cloud` provider.
    ollama_cloud => OllamaCloud,
    /// Creates a new tertiary report type for the `oMLX` provider.
    omlx => Omlx,
    /// Creates a new tertiary report type for the `OpenAI` provider.
    openai => OpenAI,
    /// Creates a new tertiary report type for the `Together` provider.
    together => Together,
    /// Creates a new tertiary report type for the `xAI` provider.
    xai => Xai,
}

impl<P, S> ReportTypeId for TertiaryReportType<P, S> {
    fn to_id(&self) -> i16 {
        match self.inner {
            TertiaryInner::Mealie => 1,
            TertiaryInner::Nextcloud => 2,
            TertiaryInner::Tandoor => 3,
            TertiaryInner::Json => 4,
            TertiaryInner::AccuChef => 5,
            TertiaryInner::BigOven => 6,
            TertiaryInner::ChefTap => 7,
            TertiaryInner::Cooklang => 8,
            TertiaryInner::CookMate => 9,
            TertiaryInner::Crouton => 10,
            TertiaryInner::Kalorio => 11,
            TertiaryInner::MasterCook => 12,
            TertiaryInner::MealMaster => 13,
            TertiaryInner::Paprika => 14,
            TertiaryInner::RecipeMD => 15,
            TertiaryInner::RecipeSage => 16,
            TertiaryInner::Rezkonv => 17,
            TertiaryInner::Saffron => 18,
            TertiaryInner::Recipya => 19,
            TertiaryInner::ComputerCuisineDeluxe => 20,
            TertiaryInner::Cookn => 21,
            TertiaryInner::CopyMeThat => 22,
            TertiaryInner::CookBook => 23,
            TertiaryInner::HomeCookin => 24,
            TertiaryInner::RecipeKeeper => 25,
            TertiaryInner::LeCollectionneurDeRecettes => 26,
            TertiaryInner::MrCook => 27,
            TertiaryInner::MyRecipeBox => 28,
            TertiaryInner::Pepperplate => 29,
            TertiaryInner::Umami => 30,
            TertiaryInner::ShopNCook => 31,
            TertiaryInner::Anthropic => 32,
            TertiaryInner::DeepSeek => 33,
            TertiaryInner::Fireworks => 34,
            TertiaryInner::Gemini => 35,
            TertiaryInner::GitHubCopilot => 36,
            TertiaryInner::LlamaCpp => 37,
            TertiaryInner::Ollama => 38,
            TertiaryInner::OllamaCloud => 39,
            TertiaryInner::Omlx => 40,
            TertiaryInner::OpenAI => 41,
            TertiaryInner::Together => 42,
            TertiaryInner::Xai => 43,
        }
    }
}

/// Represents a full report type.
pub struct ReportTypeFull<Primary, Secondary> {
    pub primary: PrimaryReportType<Primary>,
    pub secondary: Option<SecondaryReportType<Primary, Secondary>>,
    pub tertiary: Option<TertiaryReportType<Primary, Secondary>>,
}

impl ReportTypeFull<Import, Raw> {
    /// Creates a new raw import report type.
    pub const fn raw(tertiary: TertiaryReportType<Import, Raw>) -> Self {
        Self {
            primary: PrimaryReportType::<Import>::new(),
            secondary: Some(SecondaryReportType::<Import, Raw>::new()),
            tertiary: Some(tertiary),
        }
    }
}

impl ReportTypeFull<Website, ()> {
    /// Creates a new website report type.
    pub const fn website() -> Self {
        Self {
            primary: PrimaryReportType::<Website>::new(),
            secondary: None,
            tertiary: None,
        }
    }
}

impl ReportTypeFull<Import, Software> {
    /// Creates a new software import report type.
    pub const fn app(tertiary: TertiaryReportType<Import, Software>) -> Self {
        Self {
            primary: PrimaryReportType::<Import>::new(),
            secondary: Some(SecondaryReportType::<Import, Software>::new()),
            tertiary: Some(tertiary),
        }
    }
}

impl ReportTypeFull<Import, API> {
    /// Creates a new API import report type.
    pub const fn api(tertiary: TertiaryReportType<Import, API>) -> Self {
        Self {
            primary: PrimaryReportType::<Import>::new(),
            secondary: Some(SecondaryReportType::<Import, API>::new()),
            tertiary: Some(tertiary),
        }
    }
}

impl ReportTypeFull<Digitise, AI> {
    /// Creates a new Digitise with AI report type.
    pub const fn ai(tertiary: TertiaryReportType<Digitise, AI>) -> Self {
        Self {
            primary: PrimaryReportType::<Digitise>::new(),
            secondary: Some(SecondaryReportType::<Digitise, AI>::new()),
            tertiary: Some(tertiary),
        }
    }
}

/// Represents a type of primary report.
#[derive(Clone, Debug, Default, Eq, PartialEq, Identifiable, Queryable, Selectable)]
#[diesel(table_name = schema::report_types_primary)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct ReportTypePrimary {
    pub id: i16,
    pub name: String,
}

/// Represents a type of secondary report.
#[derive(Clone, Debug, Eq, PartialEq, Identifiable, Queryable, Selectable)]
#[diesel(table_name = schema::report_types_secondary)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct ReportTypeSecondary {
    pub id: i16,
    pub name: String,
}

/// Represents a type of tertiary report.
#[derive(Clone, Debug, Eq, PartialEq, Identifiable, Queryable, Selectable)]
#[diesel(table_name = schema::report_types_tertiary)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct ReportTypeTertiary {
    pub id: i16,
    pub name: String,
}
