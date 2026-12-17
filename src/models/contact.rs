use laravel::Enum;
use laravel::model::{MorphOne, MorphTo, MorphType, model, morph};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{
    Answer, CertificationAgency, Checklist, Comment, DeclarationEntity, LengthUnit, Manufacturer, PlaneAngleUnit,
    QualifyingAgency, Scope, TestLab,
};

#[morph]
pub enum Addressable {
    Manufacturer(Manufacturer),
    CertificationAgency(CertificationAgency),
    TestLab(TestLab),
    QualifyingAgency(QualifyingAgency),
    DeclarationEntity(DeclarationEntity),
    Contact(Contact),
}

#[morph]
pub enum Contactable {
    Manufacturer(Manufacturer),
    CertificationAgency(CertificationAgency),
    TestLab(TestLab),
    QualifyingAgency(QualifyingAgency),
    DeclarationEntity(DeclarationEntity),
    Comment(Comment),
    Checklist(Checklist),
}

#[morph]
pub enum Locatable {
    Address(Address),
    Answer(Answer),
    Scope(Scope),
}

#[model]
pub struct Contact {
    pub id: i64,
    pub contactable_type: MorphType<Contactable>,
    pub contactable_id: i64,
    pub contact_id: Option<String>,
    pub contact_type: Option<ContactType>,
    pub description: Option<String>,
    pub email: Option<String>,
    pub first_name: Option<String>,
    pub home_phone: Option<String>,
    pub last_name: Option<String>,
    pub middle_name: Option<String>,
    pub mobile_phone: Option<String>,
    pub preferred_contact_method: Option<PreferredContactMethod>,
    pub timezone: Option<String>,
    pub title: Option<String>,
    pub url: Option<String>,
    pub work_phone: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub contactable: MorphTo<Contactable>,
    #[morph_one(Address::addressable)]
    pub address: MorphOne<Option<Address>>,
}

#[model]
pub struct Address {
    pub id: i64,
    pub addressable_type: MorphType<Addressable>,
    pub addressable_id: i64,
    pub addr_line1: Option<String>,
    pub addr_line2: Option<String>,
    pub addr_line3: Option<String>,
    pub address_id: Option<String>,
    pub address_type: Option<String>,
    pub city: Option<String>,
    pub country: Option<String>,
    pub county: Option<String>,
    pub description: Option<String>,
    pub state_province: Option<String>,
    pub zip_postal_code: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub addressable: MorphTo<Addressable>,
    #[morph_one(Location::locatable)]
    pub location: MorphOne<Option<Location>>,
}

#[model]
pub struct Location {
    pub id: i64,
    pub locatable_type: MorphType<Locatable>,
    pub locatable_id: i64,
    pub altitude: Option<f64>,
    pub altitude_unit: Option<LengthUnit>,
    pub altitude_decimals: Option<i32>,
    pub altitude_precision: Option<i32>,
    pub description: Option<String>,
    pub elevation: Option<f64>,
    pub elevation_unit: Option<LengthUnit>,
    pub elevation_decimals: Option<i32>,
    pub elevation_precision: Option<i32>,
    pub latitude: Option<f64>,
    pub latitude_unit: Option<PlaneAngleUnit>,
    pub latitude_decimals: Option<i32>,
    pub latitude_precision: Option<i32>,
    pub location_determination_method: Option<LocationDeterminationMethod>,
    pub location_id: Option<String>,
    pub location_type: Option<LocationType>,
    pub longitude: Option<f64>,
    pub longitude_unit: Option<PlaneAngleUnit>,
    pub longitude_decimals: Option<i32>,
    pub longitude_precision: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub locatable: MorphTo<Locatable>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum ContactType {
    Engineer,
    FireMarshal,
    #[serde(rename = "IT")]
    It,
    Inspector,
    Installer,
    Investor,
    Occupant,
    OffTaker,
    Originator,
    Other,
    Owner,
    PermittingOfficial,
    ProjectManager,
    Referrer,
    ReportPreparer,
    Safety,
    Salesperson,
    Security,
    Technician,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum LocationDeterminationMethod {
    AddressGeocoding,
    AerialImage,
    EngineeringReport,
    #[serde(rename = "GPS")]
    Gps,
    Survey,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum LocationType {
    DeviceSpecific,
    GeneralProximity,
    SiteEntrance,
    Warehouse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum PreferredContactMethod {
    CellPhone,
    CellTextMessage,
    Email,
    HomePhone,
    WorkPhone,
}
