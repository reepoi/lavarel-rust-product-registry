use laravel::Enum;
use laravel::db;
use laravel::model::{BelongsTo, MorphOne, MorphTo, MorphType, model, morph};
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{
    CertificationAgency, DecimalPercentUnit, DeclarationEntity, DurationUnit, IdentifierType, LengthUnit, Manufacturer,
    MassUnit, PaymentMethod, ProdBattery, ProdCell, ProdModule, QualifyingAgency, StandardType, TestLab, WeightUnit,
};

#[morph]
#[expect(clippy::large_enum_variant, reason = "`#[morph]` variants hold models unboxed")]
pub enum Product {
    ProdCell(ProdCell),
    ProdBattery(ProdBattery),
    ProdModule(ProdModule),
}

#[morph]
#[expect(clippy::large_enum_variant, reason = "`#[morph]` variants hold models unboxed")]
pub enum Identifiable {
    Manufacturer(Manufacturer),
    CertificationAgency(CertificationAgency),
    TestLab(TestLab),
    QualifyingAgency(QualifyingAgency),
    DeclarationEntity(DeclarationEntity),
    PaymentMethod(PaymentMethod),
    ProdCell(ProdCell),
    ProdBattery(ProdBattery),
    ProdModule(ProdModule),
}

#[morph]
#[expect(clippy::large_enum_variant, reason = "`#[morph]` variants hold models unboxed")]
pub enum Dimensionable {
    ProdCell(ProdCell),
    ProdBattery(ProdBattery),
    ProdModule(ProdModule),
    Package(Package),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, db::Embed)]
pub struct ProductFields {
    pub description: Option<String>,
    pub file_folder_url: Option<String>,
    pub manufacturer_upc: Option<String>,
    pub prod_code: Option<String>,
    pub prod_datasheet_file_folder_url: Option<String>,
    pub prod_id: Option<String>,
    pub prod_id_type: Option<IdentifierType>,
    pub prod_manual_file_folder_url: Option<String>,
    pub prod_name: Option<String>,
    pub prod_type: Option<ProdType>,
    pub safety_datasheet_file_folder_url: Option<String>,
}

#[model]
pub struct AlternativeIdentifier {
    pub id: i64,
    pub identifiable_type: MorphType<Identifiable>,
    pub identifiable_id: i64,
    pub description: Option<String>,
    pub identifier: Option<String>,
    pub identifier_type: Option<IdentifierType>,
    pub source_name: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub identifiable: MorphTo<Identifiable>,
}

#[model]
pub struct Dimension {
    pub id: i64,
    pub dimensionable_type: MorphType<Dimensionable>,
    pub dimensionable_id: i64,
    pub height: Option<f64>,
    pub height_unit: Option<LengthUnit>,
    pub height_decimals: Option<i32>,
    pub height_precision: Option<i32>,
    pub length: Option<f64>,
    pub length_unit: Option<LengthUnit>,
    pub length_decimals: Option<i32>,
    pub length_precision: Option<i32>,
    pub mass: Option<f64>,
    pub mass_unit: Option<MassUnit>,
    pub mass_decimals: Option<i32>,
    pub mass_precision: Option<i32>,
    pub weight: Option<f64>,
    pub weight_unit: Option<WeightUnit>,
    pub weight_decimals: Option<i32>,
    pub weight_precision: Option<i32>,
    pub width: Option<f64>,
    pub width_unit: Option<LengthUnit>,
    pub width_decimals: Option<i32>,
    pub width_precision: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub dimensionable: MorphTo<Dimensionable>,
}

#[model]
pub struct Package {
    pub id: i64,
    pub product_type: MorphType<Product>,
    pub product_id: i64,
    pub description: Option<String>,
    pub quantity: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub product: MorphTo<Product>,
    #[morph_one(Dimension::dimensionable)]
    pub dimension: MorphOne<Option<Dimension>>,
}

#[model]
pub struct Warranty {
    pub id: i64,
    pub product_type: MorphType<Product>,
    pub product_id: i64,
    pub description: Option<String>,
    pub file_folder_url: Option<String>,
    pub warranty_duration: Option<f64>,
    pub warranty_duration_unit: Option<DurationUnit>,
    pub warranty_duration_decimals: Option<i32>,
    pub warranty_duration_precision: Option<i32>,
    pub warranty_effective_date: Option<Date>,
    pub warranty_expiration_date: Option<Date>,
    pub warranty_id: Option<String>,
    pub warranty_id_type: Option<IdentifierType>,
    pub warranty_name: Option<String>,
    pub warranty_type: Option<WarrantyType>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub product: MorphTo<Product>,
}

#[model]
pub struct SourceCountry {
    pub id: i64,
    pub product_type: MorphType<Product>,
    pub product_id: i64,
    pub attestation_url: Option<String>,
    pub country_cost_percentage: Option<f64>,
    pub country_cost_percentage_unit: Option<DecimalPercentUnit>,
    pub country_cost_percentage_decimals: Option<i32>,
    pub country_cost_percentage_precision: Option<i32>,
    pub country_of_manufacture: Option<CountryCode>,
    pub country_of_manufacture_is_not_pfe: Option<bool>,
    pub country_of_ownership_is_not_pfe: Option<bool>,
    pub manufacturer_is_not_pfe: Option<bool>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub product: MorphTo<Product>,
}

#[model]
pub struct ProdSpecification {
    pub id: i64,
    pub product_type: MorphType<Product>,
    pub product_id: i64,
    pub description: Option<String>,
    pub specification_name: Option<String>,
    pub specification_type: Option<SpecificationType>,
    pub specification_unit: Option<String>,
    pub specification_value: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub product: MorphTo<Product>,
}

#[model]
pub struct CommunicationStack {
    pub id: i64,
    pub product_type: MorphType<Product>,
    pub product_id: i64,
    pub application_protocol: Option<ApplicationProtocolType>,
    pub certification_standard: Option<StandardType>,
    pub physical_layer: Option<PhysicalLayerType>,
    pub transport_layer: Option<TransportLayerType>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub product: MorphTo<Product>,
}

#[model]
pub struct CompatibleProduct {
    pub id: i64,
    pub product_type: MorphType<Product>,
    pub product_id: i64,
    pub manufacturer_id: Option<i64>,
    pub prod_code: Option<String>,
    pub prod_id: Option<String>,
    pub prod_id_type: Option<IdentifierType>,
    pub prod_name: Option<String>,
    pub prod_type: Option<ProdType>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub product: MorphTo<Product>,
    #[belongs_to]
    pub manufacturer: BelongsTo<Option<Manufacturer>>,
}

#[model]
pub struct SubstituteProduct {
    pub id: i64,
    pub product_type: MorphType<Product>,
    pub product_id: i64,
    pub manufacturer_id: Option<i64>,
    pub prod_code: Option<String>,
    pub prod_id: Option<String>,
    pub prod_id_type: Option<IdentifierType>,
    pub prod_name: Option<String>,
    pub prod_type: Option<ProdType>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub product: MorphTo<Product>,
    #[belongs_to]
    pub manufacturer: BelongsTo<Option<Manufacturer>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum ApplicationProtocolType {
    #[serde(rename = "DNP3")]
    Dnp3,
    Modbus,
    #[serde(rename = "SEP2")]
    Sep2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "UPPERCASE")]
pub enum CountryCode {
    Ad,
    Ae,
    Af,
    Ag,
    Ai,
    Al,
    Am,
    Ao,
    Aq,
    Ar,
    As,
    At,
    Au,
    Aw,
    Ax,
    Az,
    Ba,
    Bb,
    Bd,
    Be,
    Bf,
    Bg,
    Bh,
    Bi,
    Bj,
    Bl,
    Bm,
    Bn,
    Bo,
    Bq,
    Br,
    Bs,
    Bt,
    Bv,
    Bw,
    By,
    Bz,
    Ca,
    Cc,
    Cd,
    Cf,
    Cg,
    Ch,
    Ci,
    Ck,
    Cl,
    Cm,
    Cn,
    Co,
    Cr,
    Cu,
    Cv,
    Cw,
    Cx,
    Cy,
    Cz,
    De,
    Dj,
    Dk,
    Dm,
    Do,
    Dz,
    Ec,
    Ee,
    Eg,
    Eh,
    Er,
    Es,
    Et,
    Fi,
    Fj,
    Fk,
    Fm,
    Fo,
    Fr,
    Ga,
    Gb,
    Gd,
    Ge,
    Gf,
    Gg,
    Gh,
    Gi,
    Gl,
    Gm,
    Gn,
    Gp,
    Gq,
    Gr,
    Gs,
    Gt,
    Gu,
    Gw,
    Gy,
    Hk,
    Hm,
    Hn,
    Hr,
    Ht,
    Hu,
    Id,
    Ie,
    Il,
    Im,
    In,
    Io,
    Iq,
    Ir,
    Is,
    It,
    Je,
    Jm,
    Jo,
    Jp,
    Ke,
    Kg,
    Kh,
    Ki,
    Km,
    Kn,
    Kp,
    Kr,
    Kw,
    Ky,
    Kz,
    La,
    Lb,
    Lc,
    Li,
    Lk,
    Lr,
    Ls,
    Lt,
    Lu,
    Lv,
    Ly,
    Ma,
    Mc,
    Md,
    Me,
    Mf,
    Mg,
    Mh,
    Mk,
    Ml,
    Mm,
    Mn,
    Mo,
    Mp,
    Mq,
    Mr,
    Ms,
    Mt,
    Mu,
    Mv,
    Mw,
    Mx,
    My,
    Mz,
    Na,
    Nc,
    Ne,
    Nf,
    Ng,
    Ni,
    Nl,
    No,
    Np,
    Nr,
    Nu,
    Nz,
    Om,
    Pa,
    Pe,
    Pf,
    Pg,
    Ph,
    Pk,
    Pl,
    Pm,
    Pn,
    Pr,
    Ps,
    Pt,
    Pw,
    Py,
    Qa,
    Re,
    Ro,
    Rs,
    Ru,
    Rw,
    Sa,
    Sb,
    Sc,
    Sd,
    Se,
    Sg,
    Sh,
    Si,
    Sj,
    Sk,
    Sl,
    Sm,
    Sn,
    So,
    Sr,
    Ss,
    St,
    Sv,
    Sx,
    Sy,
    Sz,
    Tc,
    Td,
    Tf,
    Tg,
    Th,
    Tj,
    Tk,
    Tl,
    Tm,
    Tn,
    To,
    Tr,
    Tt,
    Tv,
    Tw,
    Tz,
    Ua,
    Ug,
    Um,
    Us,
    Uy,
    Uz,
    Va,
    Vc,
    Ve,
    Vg,
    Vi,
    Vn,
    Vu,
    Wf,
    Ws,
    Ye,
    Yt,
    Za,
    Zm,
    Zw,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum PhysicalLayerType {
    Ethernet,
    #[serde(rename = "RS232")]
    Rs232,
    #[serde(rename = "RS485")]
    Rs485,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum ProdType {
    ProdACDisconnectSwitch,
    ProdBattery,
    ProdBatteryManagementSystem,
    ProdCell,
    ProdCombiner,
    ProdConnector,
    ProdController,
    ProdDCDisconnectSwitch,
    ProdGenerator,
    ProdInverter,
    ProdLogger,
    ProdMetStation,
    ProdMeter,
    ProdModule,
    ProdMounting,
    ProdOptimizer,
    ProdRacking,
    ProdString,
    ProdThermostat,
    ProdTracker,
    ProdTransformer,
    ProdWire,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum SpecificationType {
    Height,
    InputCurrent,
    InputPower,
    InputVoltage,
    Length,
    Mass,
    OperatingTemperatureHighLimit,
    OperatingTemperatureLowLimit,
    Other,
    OutputCurrent,
    OutputPower,
    OutputVoltage,
    Weight,
    Width,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum TransportLayerType {
    Serial,
    #[serde(rename = "TCP")]
    Tcp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum WarrantyType {
    Material,
    Other,
    Performance,
    Service,
}
