use laravel::Enum;
use laravel::model::{BelongsTo, HasOne, MorphTo, MorphType, model};
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{
    CertificationAgency, DeclarationEntity, IdentifierType, Product, QualifyingAgency, StandardType, TestLab,
};

#[model]
pub struct ProdCertification {
    pub id: i64,
    pub product_type: MorphType<Product>,
    pub product_id: i64,
    pub certification_agency_id: Option<i64>,
    pub test_lab_id: Option<i64>,
    pub certificate_value: Option<String>,
    pub certification_date: Option<Date>,
    pub certification_expiration_date: Option<Date>,
    pub certification_name: Option<String>,
    pub certification_standard: Option<StandardType>,
    pub description: Option<String>,
    pub file_folder_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub product: MorphTo<Product>,
    #[belongs_to]
    pub certification_agency: BelongsTo<Option<CertificationAgency>>,
    #[has_one]
    pub firmware: HasOne<Option<Firmware>>,
    #[belongs_to]
    pub test_lab: BelongsTo<Option<TestLab>>,
}

#[model]
pub struct Firmware {
    pub id: i64,
    pub prod_certification_id: i64,
    pub firmware_version: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_one]
    pub checksum: HasOne<Option<Checksum>>,
}

#[model]
pub struct Checksum {
    pub id: i64,
    pub firmware_id: i64,
    pub checksum_detail: Option<String>,
    pub checksum_key: Option<String>,
    pub checksum_type: Option<ChecksumType>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ProdDeclaration {
    pub id: i64,
    pub product_type: MorphType<Product>,
    pub product_id: i64,
    pub declaration_entity_id: Option<i64>,
    pub declaration_date: Option<Date>,
    pub declaration_id: Option<String>,
    pub declaration_id_type: Option<IdentifierType>,
    pub declaration_name: Option<String>,
    pub description: Option<String>,
    pub file_folder_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub product: MorphTo<Product>,
    #[belongs_to]
    pub declaration_entity: BelongsTo<Option<DeclarationEntity>>,
}

#[model]
pub struct ProdQualification {
    pub id: i64,
    pub product_type: MorphType<Product>,
    pub product_id: i64,
    pub qualifying_agency_id: Option<i64>,
    pub qualification_expiration_date: Option<Date>,
    pub qualification_listing_date: Option<Date>,
    pub qualification_notes: Option<String>,
    pub update_last: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub product: MorphTo<Product>,
    #[belongs_to]
    pub qualifying_agency: BelongsTo<Option<QualifyingAgency>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum ChecksumType {
    #[serde(rename = "CRC")]
    Crc,
    #[serde(rename = "Keccak_256")]
    Keccak256,
    #[serde(rename = "MD5")]
    Md5,
    #[serde(rename = "SHA1")]
    Sha1,
    #[serde(rename = "SHA2")]
    Sha2,
    #[serde(rename = "SHA3")]
    Sha3,
}
