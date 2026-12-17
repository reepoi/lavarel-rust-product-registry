use laravel::Enum;
use laravel::model::{HasMany, HasOne, MorphMany, MorphOne, MorphTo, MorphType, model, morph};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Comment, Contact, IdentifierType, Location, PaymentMethod, Product};

#[morph]
pub enum Scopeable {
    Comment(Comment),
    Checklist(Checklist),
}

#[morph]
pub enum Taggable {
    PaymentMethod(PaymentMethod),
    Comment(Comment),
    Checklist(Checklist),
}

#[model]
pub struct HardwareBom {
    pub id: i64,
    pub product_type: MorphType<Product>,
    pub product_id: i64,
    pub file_folder_url: Option<String>,
    pub hardware_bom_id: Option<String>,
    pub hardware_bom_id_type: Option<IdentifierType>,
    pub hardware_bom_version: Option<String>,
    pub prod_code: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub product: MorphTo<Product>,
    #[has_one]
    pub material_disclosure_checklist: HasOne<Option<Checklist>>,
}

#[model]
pub struct Checklist {
    pub id: i64,
    pub hardware_bom_id: i64,
    pub checklist_date: Option<Timestamp>,
    pub checklist_template_id: Option<String>,
    pub checklist_template_id_type: Option<IdentifierType>,
    pub description: Option<String>,
    pub transaction_id: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub answers: HasMany<Answer>,
    #[morph_many(Contact::contactable)]
    pub contacts: MorphMany<Contact>,
    #[has_many]
    pub questions: HasMany<Question>,
    #[morph_one(Scope::scopeable)]
    pub scope: MorphOne<Option<Scope>>,
    #[morph_many(Tag::taggable)]
    pub tags: MorphMany<Tag>,
}

#[model]
pub struct Question {
    pub id: i64,
    pub checklist_id: i64,
    pub answer_range_max: Option<f64>,
    pub answer_range_max_decimals: Option<i32>,
    pub answer_range_max_precision: Option<i32>,
    pub answer_range_min: Option<f64>,
    pub answer_range_min_decimals: Option<i32>,
    pub answer_range_min_precision: Option<i32>,
    pub answer_type: Option<AnswerType>,
    pub display_seq_number: Option<i64>,
    pub question_help: Option<String>,
    pub question_id: Option<String>,
    pub question_label: Option<String>,
    pub question_units: Option<String>,
    pub requirement_level: Option<RequirementLevel>,
    pub requirement_notes: Option<String>,
    pub section_name: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub answer_options: HasMany<AnswerOption>,
}

#[model]
pub struct AnswerOption {
    pub id: i64,
    pub question_id: i64,
    pub value: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Answer {
    pub id: i64,
    pub checklist_id: i64,
    pub answer_value: Option<String>,
    pub file_folder_url: Option<String>,
    pub question_id: Option<String>,
    pub transaction_line_id: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub answer_values: HasMany<AnswerValue>,
    #[morph_one(Location::locatable)]
    pub location: MorphOne<Option<Location>>,
}

#[model]
pub struct AnswerValue {
    pub id: i64,
    pub answer_id: i64,
    pub value: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Scope {
    pub id: i64,
    pub scopeable_type: MorphType<Scopeable>,
    pub scopeable_id: i64,
    pub description: Option<String>,
    pub file_folder_url: Option<String>,
    pub scope_id: Option<String>,
    pub scope_type: Option<ScopeType>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub scopeable: MorphTo<Scopeable>,
    #[morph_one(Location::locatable)]
    pub location: MorphOne<Option<Location>>,
}

#[model]
pub struct Tag {
    pub id: i64,
    pub taggable_type: MorphType<Taggable>,
    pub taggable_id: i64,
    pub value: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub taggable: MorphTo<Taggable>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum AnswerType {
    Date,
    EnumeratedMultiple,
    EnumeratedSingle,
    File,
    Numeric,
    Text,
    #[serde(rename = "URL")]
    Url,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum RequirementLevel {
    ConditionallyRequired,
    Optional,
    Required,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum ScopeType {
    Assembly,
    Component,
    Device,
    GeoRegion,
    PVSystem,
    Portfolio,
    Project,
    Site,
    Task,
}
