use laravel::Enum;
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, MorphMany, MorphOne, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{
    AlternativeIdentifier, AreaUnit, CommunicationStack, CompatibleProduct, DecimalPercentUnit, Dimension,
    ElectricCurrentUnit, ElectricalPowerUnit, HardwareBom, LengthUnit, Manufacturer, Package, PowerUnit, PressureUnit,
    ProdCell, ProdCertification, ProdDeclaration, ProdQualification, ProdSpecification, ProdType, ProductFields,
    SourceCountry, SubstituteProduct, TempCoefficientUnit, TemperatureUnit, VoltageUnit, Warranty,
};

#[model]
pub struct ProdModule {
    pub id: i64,
    #[embed(prefix = "")]
    pub product: ProductFields,
    pub manufacturer_id: Option<i64>,
    pub prod_cell_id: Option<i64>,
    pub backsheet_color: Option<BacksheetColor>,
    pub backsheet_material: Option<String>,
    pub bifaciality_factor: Option<f64>,
    pub bifaciality_factor_decimals: Option<i32>,
    pub bifaciality_factor_precision: Option<i32>,
    pub bypass_diode_quantity: Option<i64>,
    pub cable_connector: Option<String>,
    pub cable_cross_section_area: Option<f64>,
    pub cable_cross_section_area_unit: Option<AreaUnit>,
    pub cable_cross_section_area_decimals: Option<i32>,
    pub cable_cross_section_area_precision: Option<i32>,
    pub cable_length: Option<f64>,
    pub cable_length_unit: Option<LengthUnit>,
    pub cable_length_decimals: Option<i32>,
    pub cable_length_precision: Option<i32>,
    pub cell_count: Option<i64>,
    pub cell_strings_parallel_quantity: Option<i64>,
    pub cells_in_series: Option<i64>,
    pub current_bypass_diode_rated: Option<f64>,
    pub current_bypass_diode_rated_unit: Option<ElectricCurrentUnit>,
    pub current_bypass_diode_rated_decimals: Option<i32>,
    pub current_bypass_diode_rated_precision: Option<i32>,
    pub frame_color: Option<FrameColor>,
    pub frame_material_type: Option<FrameMaterialType>,
    pub fuse_series_rating: Option<f64>,
    pub fuse_series_rating_unit: Option<ElectricCurrentUnit>,
    pub fuse_series_rating_decimals: Option<i32>,
    pub fuse_series_rating_precision: Option<i32>,
    pub is_bipv: Option<bool>,
    pub is_bifacial: Option<bool>,
    pub junction_box_protection_certification: Option<String>,
    pub mechanical_load_max: Option<f64>,
    pub mechanical_load_max_unit: Option<PressureUnit>,
    pub mechanical_load_max_decimals: Option<i32>,
    pub mechanical_load_max_precision: Option<i32>,
    pub module_area: Option<f64>,
    pub module_area_unit: Option<AreaUnit>,
    pub module_area_decimals: Option<i32>,
    pub module_area_precision: Option<i32>,
    pub module_busbar_description: Option<String>,
    pub module_interconnect_type: Option<ModuleInterconnectType>,
    pub module_style: Option<ModuleStyle>,
    pub power_stc: Option<f64>,
    pub power_stc_unit: Option<ElectricalPowerUnit>,
    pub power_stc_decimals: Option<i32>,
    pub power_stc_precision: Option<i32>,
    pub power_stc_degradation_rate_annual: Option<f64>,
    pub power_stc_degradation_rate_annual_unit: Option<DecimalPercentUnit>,
    pub power_stc_degradation_rate_annual_decimals: Option<i32>,
    pub power_stc_degradation_rate_annual_precision: Option<i32>,
    pub power_tolerance_max: Option<f64>,
    pub power_tolerance_max_unit: Option<DecimalPercentUnit>,
    pub power_tolerance_max_decimals: Option<i32>,
    pub power_tolerance_max_precision: Option<i32>,
    pub power_tolerance_min: Option<f64>,
    pub power_tolerance_min_unit: Option<DecimalPercentUnit>,
    pub power_tolerance_min_decimals: Option<i32>,
    pub power_tolerance_min_precision: Option<i32>,
    pub shade_response: Option<String>,
    pub surface_coating: Option<String>,
    pub temperature_coefficient_max_power_current: Option<f64>,
    pub temperature_coefficient_max_power_current_unit: Option<TempCoefficientUnit>,
    pub temperature_coefficient_max_power_current_decimals: Option<i32>,
    pub temperature_coefficient_max_power_current_precision: Option<i32>,
    pub temperature_coefficient_max_power_voltage: Option<f64>,
    pub temperature_coefficient_max_power_voltage_unit: Option<TempCoefficientUnit>,
    pub temperature_coefficient_max_power_voltage_decimals: Option<i32>,
    pub temperature_coefficient_max_power_voltage_precision: Option<i32>,
    pub temperature_coefficient_maximum_power: Option<f64>,
    pub temperature_coefficient_maximum_power_unit: Option<TempCoefficientUnit>,
    pub temperature_coefficient_maximum_power_decimals: Option<i32>,
    pub temperature_coefficient_maximum_power_precision: Option<i32>,
    pub temperature_coefficient_open_circuit_voltage: Option<f64>,
    pub temperature_coefficient_open_circuit_voltage_unit: Option<TempCoefficientUnit>,
    pub temperature_coefficient_open_circuit_voltage_decimals: Option<i32>,
    pub temperature_coefficient_open_circuit_voltage_precision: Option<i32>,
    pub temperature_coefficient_short_circuit_current: Option<f64>,
    pub temperature_coefficient_short_circuit_current_unit: Option<TempCoefficientUnit>,
    pub temperature_coefficient_short_circuit_current_decimals: Option<i32>,
    pub temperature_coefficient_short_circuit_current_precision: Option<i32>,
    pub temperature_maximum_operating: Option<f64>,
    pub temperature_maximum_operating_unit: Option<TemperatureUnit>,
    pub temperature_maximum_operating_decimals: Option<i32>,
    pub temperature_maximum_operating_precision: Option<i32>,
    pub temperature_minimum_operating: Option<f64>,
    pub temperature_minimum_operating_unit: Option<TemperatureUnit>,
    pub temperature_minimum_operating_decimals: Option<i32>,
    pub temperature_minimum_operating_precision: Option<i32>,
    pub temperature_noct: Option<f64>,
    pub temperature_noct_unit: Option<TemperatureUnit>,
    pub temperature_noct_decimals: Option<i32>,
    pub temperature_noct_precision: Option<i32>,
    pub voltage_bypass_diode_rated: Option<f64>,
    pub voltage_bypass_diode_rated_unit: Option<VoltageUnit>,
    pub voltage_bypass_diode_rated_decimals: Option<i32>,
    pub voltage_bypass_diode_rated_precision: Option<i32>,
    pub voltage_system_max: Option<f64>,
    pub voltage_system_max_unit: Option<VoltageUnit>,
    pub voltage_system_max_decimals: Option<i32>,
    pub voltage_system_max_precision: Option<i32>,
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
    #[has_many]
    pub module_elect_ratings: HasMany<ModuleElectRating>,
    #[belongs_to]
    pub prod_cell: BelongsTo<Option<ProdCell>>,
    #[has_one]
    pub prod_glazing: HasOne<Option<ProdGlazing>>,
}

#[factory(ProdModule)]
pub struct ProdModuleFactory;

impl ProdModuleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ProdModule> {
        let product = ProductFields {
            prod_name: Some(fake.words(3)),
            prod_code: Some(fake.alphanumeric(10)),
            prod_type: Some(ProdType::ProdModule),
            ..ProductFields::default()
        };

        create!(ProdModule {
            product,
            power_stc: fake.float(300.0..=600.0),
            power_stc_unit: ElectricalPowerUnit::Watt,
            cell_count: fake.number(60..=144),
        })
    }
}

#[model]
pub struct ModuleElectRating {
    pub id: i64,
    pub prod_module_id: i64,
    pub current_maximum_power: Option<f64>,
    pub current_maximum_power_unit: Option<ElectricCurrentUnit>,
    pub current_maximum_power_decimals: Option<i32>,
    pub current_maximum_power_precision: Option<i32>,
    pub current_short_circuit: Option<f64>,
    pub current_short_circuit_unit: Option<ElectricCurrentUnit>,
    pub current_short_circuit_decimals: Option<i32>,
    pub current_short_circuit_precision: Option<i32>,
    pub module_efficiency: Option<f64>,
    pub module_efficiency_unit: Option<DecimalPercentUnit>,
    pub module_efficiency_decimals: Option<i32>,
    pub module_efficiency_precision: Option<i32>,
    pub module_rating_condition: Option<ModuleRatingCondition>,
    pub power_dc: Option<f64>,
    pub power_dc_unit: Option<PowerUnit>,
    pub power_dc_decimals: Option<i32>,
    pub power_dc_precision: Option<i32>,
    pub voltage_maximum_power: Option<f64>,
    pub voltage_maximum_power_unit: Option<VoltageUnit>,
    pub voltage_maximum_power_decimals: Option<i32>,
    pub voltage_maximum_power_precision: Option<i32>,
    pub voltage_open_circuit: Option<f64>,
    pub voltage_open_circuit_unit: Option<VoltageUnit>,
    pub voltage_open_circuit_decimals: Option<i32>,
    pub voltage_open_circuit_precision: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ProdGlazing {
    pub id: i64,
    pub prod_module_id: i64,
    pub description: Option<String>,
    pub file_folder_url: Option<String>,
    pub glazing_back: Option<String>,
    pub glazing_front: Option<String>,
    pub glazing_thickness_back: Option<f64>,
    pub glazing_thickness_back_unit: Option<LengthUnit>,
    pub glazing_thickness_back_decimals: Option<i32>,
    pub glazing_thickness_back_precision: Option<i32>,
    pub glazing_thickness_front: Option<f64>,
    pub glazing_thickness_front_unit: Option<LengthUnit>,
    pub glazing_thickness_front_decimals: Option<i32>,
    pub glazing_thickness_front_precision: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum BacksheetColor {
    Black,
    Glass,
    White,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum FrameColor {
    Black,
    None,
    Other,
    Silver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum FrameMaterialType {
    AluminumAlloyAnodized,
    AluminumAnodized,
    AluminumOther,
    Fiberglass,
    Frameless,
    Other,
    Plastic,
    Steel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum ModuleInterconnectType {
    #[serde(rename = "BC")]
    Bc,
    Foil,
    Other,
    Ribbon,
    Shingling,
    SmartWire,
    Wire,
    #[serde(rename = "ZBB")]
    Zbb,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum ModuleRatingCondition {
    #[serde(rename = "LIC")]
    Lic,
    #[serde(rename = "NOCT")]
    Noct,
    #[serde(rename = "PTC")]
    Ptc,
    #[serde(rename = "STC")]
    Stc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum ModuleStyle {
    Other,
    SiliconWafer,
    Tandem,
    ThinFilm,
}
