use laravel::Enum;
use laravel::model::{BelongsTo, Faker, IntoCreate, MorphMany, MorphOne, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{
    AlternativeIdentifier, CommunicationStack, CompatibleProduct, Dimension, HardwareBom, Manufacturer, Package,
    ProdCertification, ProdDeclaration, ProdQualification, ProdSpecification, ProdType, ProductFields, SourceCountry,
    SubstituteProduct, Warranty,
};

#[model]
pub struct ProdCell {
    pub id: i64,
    #[embed(prefix = "")]
    pub product: ProductFields,
    pub manufacturer_id: Option<i64>,
    pub cell_color: Option<String>,
    pub cell_configuration_type: Option<CellConfigurationType>,
    pub cell_cut_type: Option<CellCutType>,
    pub cell_technology_type: Option<CellTechnology>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_many(AlternativeIdentifier::identifiable)]
    pub alternative_identifiers: MorphMany<AlternativeIdentifier>,
    #[morph_many(CommunicationStack::product)]
    pub communication_stacks: MorphMany<CommunicationStack>,
    #[morph_many(CompatibleProduct::product)]
    pub compatible_products: MorphMany<CompatibleProduct>,
    #[morph_one(Dimension::dimensionable)]
    pub dimension: MorphOne<Option<Dimension>>,
    #[morph_many(HardwareBom::product)]
    pub hardware_boms: MorphMany<HardwareBom>,
    #[belongs_to]
    pub manufacturer: BelongsTo<Option<Manufacturer>>,
    #[morph_many(Package::product)]
    pub packages: MorphMany<Package>,
    #[morph_many(ProdCertification::product)]
    pub prod_certifications: MorphMany<ProdCertification>,
    #[morph_many(ProdDeclaration::product)]
    pub prod_declarations: MorphMany<ProdDeclaration>,
    #[morph_many(ProdQualification::product)]
    pub prod_qualifications: MorphMany<ProdQualification>,
    #[morph_many(ProdSpecification::product)]
    pub prod_specifications: MorphMany<ProdSpecification>,
    #[morph_many(SourceCountry::product)]
    pub source_countries: MorphMany<SourceCountry>,
    #[morph_many(SubstituteProduct::product)]
    pub substitute_products: MorphMany<SubstituteProduct>,
    #[morph_many(Warranty::product)]
    pub warranties: MorphMany<Warranty>,
}

#[factory(ProdCell)]
pub struct ProdCellFactory;

impl ProdCellFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ProdCell> {
        let product = ProductFields {
            prod_name: Some(fake.words(3)),
            prod_type: Some(ProdType::ProdCell),
            ..ProductFields::default()
        };

        create!(ProdCell {
            product,
            cell_technology_type: CellTechnology::MonoSi
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum CellConfigurationType {
    FourTerminalsMechanicallyStacked,
    FourTerminalsSpectrumSplit,
    LateralInterconnections,
    SingleJunction,
    ThreeTerminalsMonolithic,
    TwoTerminalsMechanicallyStacked,
    TwoTerminalsMonolithic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum CellCutType {
    Fifth,
    Full,
    Half,
    Quarter,
    Sixth,
    Third,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum CellTechnology {
    ASi,
    #[serde(rename = "Al_BSF")]
    AlBsf,
    #[serde(rename = "CIGS")]
    Cigs,
    CdTe,
    #[serde(rename = "HJT")]
    Hjt,
    MonoSi,
    Other,
    #[serde(rename = "PERC")]
    Perc,
    Perovskite,
    PolySi,
    TOPCon,
}
