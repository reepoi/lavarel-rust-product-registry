use laravel::Enum;
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, MorphMany, MorphOne, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{
    AlternativeIdentifier, CommunicationStack, CompatibleProduct, DecimalPercentUnit, Dimension, DurationUnit,
    ElectricCurrentUnit, ElectricalEnergyUnit, ElectricalPowerUnit, HardwareBom, LengthUnit, Manufacturer, Package,
    PowerUnit, ProdCertification, ProdDeclaration, ProdQualification, ProdSpecification, ProdType, ProductFields,
    SourceCountry, SubstituteProduct, TemperatureUnit, VoltageUnit, Warranty,
};

#[model]
pub struct ProdBattery {
    pub id: i64,
    #[embed(prefix = "")]
    pub product: ProductFields,
    pub manufacturer_id: Option<i64>,
    pub altitude_installation_max: Option<f64>,
    pub altitude_installation_max_unit: Option<LengthUnit>,
    pub altitude_installation_max_decimals: Option<i32>,
    pub altitude_installation_max_precision: Option<i32>,
    pub battery_chemistry_type: Option<BatteryChemistry>,
    pub capacity_energy_degradation_rate_annual: Option<f64>,
    pub capacity_energy_degradation_rate_annual_unit: Option<DecimalPercentUnit>,
    pub capacity_energy_degradation_rate_annual_decimals: Option<i32>,
    pub capacity_energy_degradation_rate_annual_precision: Option<i32>,
    pub depth_of_discharge_max: Option<f64>,
    pub depth_of_discharge_max_unit: Option<DecimalPercentUnit>,
    pub depth_of_discharge_max_decimals: Option<i32>,
    pub depth_of_discharge_max_precision: Option<i32>,
    pub efficiency_battery_round_trip: Option<f64>,
    pub efficiency_battery_round_trip_unit: Option<DecimalPercentUnit>,
    pub efficiency_battery_round_trip_decimals: Option<i32>,
    pub efficiency_battery_round_trip_precision: Option<i32>,
    pub energy_capacity_nominal: Option<f64>,
    pub energy_capacity_nominal_unit: Option<ElectricalEnergyUnit>,
    pub energy_capacity_nominal_decimals: Option<i32>,
    pub energy_capacity_nominal_precision: Option<i32>,
    pub energy_capacity_usable: Option<f64>,
    pub energy_capacity_usable_unit: Option<ElectricalEnergyUnit>,
    pub energy_capacity_usable_decimals: Option<i32>,
    pub energy_capacity_usable_precision: Option<i32>,
    pub temperature_maximum_operating: Option<f64>,
    pub temperature_maximum_operating_unit: Option<TemperatureUnit>,
    pub temperature_maximum_operating_decimals: Option<i32>,
    pub temperature_maximum_operating_precision: Option<i32>,
    pub temperature_minimum_operating: Option<f64>,
    pub temperature_minimum_operating_unit: Option<TemperatureUnit>,
    pub temperature_minimum_operating_decimals: Option<i32>,
    pub temperature_minimum_operating_precision: Option<i32>,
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
    #[has_one]
    pub dc_input: HasOne<Option<DcInput>>,
    #[has_one]
    pub dc_output: HasOne<Option<DcOutput>>,
}

#[factory(ProdBattery)]
pub struct ProdBatteryFactory;

impl ProdBatteryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ProdBattery> {
        let product = ProductFields {
            prod_name: Some(fake.words(3)),
            prod_code: Some(fake.alphanumeric(10)),
            prod_type: Some(ProdType::ProdBattery),
            ..ProductFields::default()
        };

        create!(ProdBattery {
            product,
            battery_chemistry_type: BatteryChemistry::LiFePO4,
            energy_capacity_nominal: fake.float(5.0..=20.0),
            energy_capacity_nominal_unit: ElectricalEnergyUnit::KilowattHour,
        })
    }
}

#[model]
pub struct DcInput {
    pub id: i64,
    pub prod_battery_id: i64,
    pub mppt_number: Option<i64>,
    pub power_dc_continuous_max: Option<f64>,
    pub power_dc_continuous_max_unit: Option<ElectricalPowerUnit>,
    pub power_dc_continuous_max_decimals: Option<i32>,
    pub power_dc_continuous_max_precision: Option<i32>,
    pub voltage_dc_max: Option<f64>,
    pub voltage_dc_max_unit: Option<VoltageUnit>,
    pub voltage_dc_max_decimals: Option<i32>,
    pub voltage_dc_max_precision: Option<i32>,
    pub voltage_dc_min: Option<f64>,
    pub voltage_dc_min_unit: Option<VoltageUnit>,
    pub voltage_dc_min_decimals: Option<i32>,
    pub voltage_dc_min_precision: Option<i32>,
    pub voltage_dc_nom: Option<f64>,
    pub voltage_dc_nom_unit: Option<VoltageUnit>,
    pub voltage_dc_nom_decimals: Option<i32>,
    pub voltage_dc_nom_precision: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub mppts: HasMany<Mppt>,
}

#[model]
pub struct Mppt {
    pub id: i64,
    pub dc_input_id: i64,
    pub current_dc_max: Option<f64>,
    pub current_dc_max_unit: Option<ElectricCurrentUnit>,
    pub current_dc_max_decimals: Option<i32>,
    pub current_dc_max_precision: Option<i32>,
    pub current_short_circuit_max: Option<f64>,
    pub current_short_circuit_max_unit: Option<ElectricCurrentUnit>,
    pub current_short_circuit_max_decimals: Option<i32>,
    pub current_short_circuit_max_precision: Option<i32>,
    pub mppt_input_strings: Option<i64>,
    pub voltage_mppt_max: Option<f64>,
    pub voltage_mppt_max_unit: Option<VoltageUnit>,
    pub voltage_mppt_max_decimals: Option<i32>,
    pub voltage_mppt_max_precision: Option<i32>,
    pub voltage_mppt_min: Option<f64>,
    pub voltage_mppt_min_unit: Option<VoltageUnit>,
    pub voltage_mppt_min_decimals: Option<i32>,
    pub voltage_mppt_min_precision: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct DcOutput {
    pub id: i64,
    pub prod_battery_id: i64,
    pub current_dc_max: Option<f64>,
    pub current_dc_max_unit: Option<ElectricCurrentUnit>,
    pub current_dc_max_decimals: Option<i32>,
    pub current_dc_max_precision: Option<i32>,
    pub power_dc_continuous_max: Option<f64>,
    pub power_dc_continuous_max_unit: Option<ElectricalPowerUnit>,
    pub power_dc_continuous_max_decimals: Option<i32>,
    pub power_dc_continuous_max_precision: Option<i32>,
    pub power_dc_max: Option<f64>,
    pub power_dc_max_unit: Option<ElectricalPowerUnit>,
    pub power_dc_max_decimals: Option<i32>,
    pub power_dc_max_precision: Option<i32>,
    pub voltage_dc_max: Option<f64>,
    pub voltage_dc_max_unit: Option<VoltageUnit>,
    pub voltage_dc_max_decimals: Option<i32>,
    pub voltage_dc_max_precision: Option<i32>,
    pub voltage_dc_min: Option<f64>,
    pub voltage_dc_min_unit: Option<VoltageUnit>,
    pub voltage_dc_min_decimals: Option<i32>,
    pub voltage_dc_min_precision: Option<i32>,
    pub voltage_dc_nom: Option<f64>,
    pub voltage_dc_nom_unit: Option<VoltageUnit>,
    pub voltage_dc_nom_decimals: Option<i32>,
    pub voltage_dc_nom_precision: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub power_dc_peaks: HasMany<PowerDcPeak>,
}

#[model]
pub struct PowerDcPeak {
    pub id: i64,
    pub dc_output_id: i64,
    pub duration: Option<f64>,
    pub duration_unit: Option<DurationUnit>,
    pub duration_decimals: Option<i32>,
    pub duration_precision: Option<i32>,
    pub power_dc: Option<f64>,
    pub power_dc_unit: Option<PowerUnit>,
    pub power_dc_decimals: Option<i32>,
    pub power_dc_precision: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum BatteryChemistry {
    Hybrid,
    LeadAcid,
    LeadAcidAGM,
    LeadAcidFlooded,
    LeadAcidGel,
    LeadAcidSealed,
    LiFePO4,
    LiIon,
    LiPoly,
    NaS,
    NiCd,
    NiFe,
    NiMH,
    Other,
    PbC,
}
