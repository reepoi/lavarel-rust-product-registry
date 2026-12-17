use laravel::Enum;
use laravel::db;
use laravel::model::{
    Faker, HasMany, IntoCreate, MorphMany, MorphOne, MorphTo, MorphType, create, factory, model, morph,
};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Address, AlternativeIdentifier, Contact, IdentifierType, Scope, Tag};

#[morph]
pub enum Entity {
    Manufacturer(Manufacturer),
    CertificationAgency(CertificationAgency),
    TestLab(TestLab),
    QualifyingAgency(QualifyingAgency),
    DeclarationEntity(DeclarationEntity),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, db::Embed)]
pub struct EntityFields {
    pub description: Option<String>,
    pub email: Option<String>,
    pub entity_role: Option<EntityRole>,
    pub legal_entity_identifier: Option<String>,
    pub legal_entity_identifier_type: Option<IdentifierType>,
    pub tax_id: Option<String>,
    pub url: Option<String>,
    pub work_phone: Option<String>,
}

#[model]
pub struct Manufacturer {
    pub id: i64,
    #[embed(prefix = "")]
    pub entity: EntityFields,
    pub manufacturer_code: Option<String>,
    pub manufacturer_id: Option<String>,
    pub manufacturer_id_type: Option<IdentifierType>,
    pub manufacturer_name: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_many(Address::addressable)]
    pub addresses: MorphMany<Address>,
    #[morph_many(AlternativeIdentifier::identifiable)]
    pub alternative_identifiers: MorphMany<AlternativeIdentifier>,
    #[morph_many(Contact::contactable)]
    pub contacts: MorphMany<Contact>,
    #[morph_many(CreditRating::entity)]
    pub credit_ratings: MorphMany<CreditRating>,
    #[morph_many(PaymentMethod::entity)]
    pub payment_methods: MorphMany<PaymentMethod>,
}

#[factory(Manufacturer)]
pub struct ManufacturerFactory;

impl ManufacturerFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Manufacturer> {
        let entity = EntityFields {
            entity_role: Some(EntityRole::Manufacturer),
            url: Some(fake.url()),
            ..EntityFields::default()
        };

        create!(Manufacturer {
            entity,
            manufacturer_name: fake.company()
        })
    }
}

#[model]
pub struct CertificationAgency {
    pub id: i64,
    #[embed(prefix = "")]
    pub entity: EntityFields,
    pub certification_agency_id: Option<String>,
    pub certification_agency_name: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_many(Address::addressable)]
    pub addresses: MorphMany<Address>,
    #[morph_many(AlternativeIdentifier::identifiable)]
    pub alternative_identifiers: MorphMany<AlternativeIdentifier>,
    #[morph_many(Contact::contactable)]
    pub contacts: MorphMany<Contact>,
    #[morph_many(CreditRating::entity)]
    pub credit_ratings: MorphMany<CreditRating>,
    #[morph_many(PaymentMethod::entity)]
    pub payment_methods: MorphMany<PaymentMethod>,
}

#[model]
pub struct TestLab {
    pub id: i64,
    #[embed(prefix = "")]
    pub entity: EntityFields,
    pub test_lab_id: Option<String>,
    pub test_lab_name: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_many(Address::addressable)]
    pub addresses: MorphMany<Address>,
    #[morph_many(AlternativeIdentifier::identifiable)]
    pub alternative_identifiers: MorphMany<AlternativeIdentifier>,
    #[morph_many(Contact::contactable)]
    pub contacts: MorphMany<Contact>,
    #[morph_many(CreditRating::entity)]
    pub credit_ratings: MorphMany<CreditRating>,
    #[morph_many(PaymentMethod::entity)]
    pub payment_methods: MorphMany<PaymentMethod>,
}

#[model]
pub struct QualifyingAgency {
    pub id: i64,
    #[embed(prefix = "")]
    pub entity: EntityFields,
    pub qualifying_agency_id: Option<String>,
    pub qualifying_agency_name: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_many(Address::addressable)]
    pub addresses: MorphMany<Address>,
    #[morph_many(AlternativeIdentifier::identifiable)]
    pub alternative_identifiers: MorphMany<AlternativeIdentifier>,
    #[morph_many(Contact::contactable)]
    pub contacts: MorphMany<Contact>,
    #[morph_many(CreditRating::entity)]
    pub credit_ratings: MorphMany<CreditRating>,
    #[morph_many(PaymentMethod::entity)]
    pub payment_methods: MorphMany<PaymentMethod>,
}

#[model]
pub struct DeclarationEntity {
    pub id: i64,
    #[embed(prefix = "")]
    pub entity: EntityFields,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_many(Address::addressable)]
    pub addresses: MorphMany<Address>,
    #[morph_many(AlternativeIdentifier::identifiable)]
    pub alternative_identifiers: MorphMany<AlternativeIdentifier>,
    #[morph_many(Contact::contactable)]
    pub contacts: MorphMany<Contact>,
    #[morph_many(CreditRating::entity)]
    pub credit_ratings: MorphMany<CreditRating>,
    #[morph_many(PaymentMethod::entity)]
    pub payment_methods: MorphMany<PaymentMethod>,
}

#[model]
pub struct CreditRating {
    pub id: i64,
    pub entity_type: MorphType<Entity>,
    pub entity_id: i64,
    pub credit_score: Option<String>,
    pub credit_score_source: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub entity: MorphTo<Entity>,
}

#[model]
pub struct PaymentMethod {
    pub id: i64,
    pub entity_type: MorphType<Entity>,
    pub entity_id: i64,
    pub payment_method_name: Option<String>,
    pub payment_token: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_to]
    pub entity: MorphTo<Entity>,
    #[morph_many(AlternativeIdentifier::identifiable)]
    pub alternative_identifiers: MorphMany<AlternativeIdentifier>,
    #[has_many]
    pub comments: HasMany<Comment>,
    #[morph_many(Tag::taggable)]
    pub tags: MorphMany<Tag>,
}

#[model]
pub struct Comment {
    pub id: i64,
    pub payment_method_id: i64,
    pub comment_date: Option<Timestamp>,
    pub comment_id: Option<String>,
    pub comment_id_type: Option<IdentifierType>,
    pub comment_text: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[morph_many(Contact::contactable)]
    pub contacts: MorphMany<Contact>,
    #[morph_one(Scope::scopeable)]
    pub scope: MorphOne<Option<Scope>>,
    #[morph_many(Tag::taggable)]
    pub tags: MorphMany<Tag>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum EntityRole {
    Aggregator,
    Auditor,
    AuthorityHavingJurisdiction,
    CertificationAgency,
    Financier,
    GovernmentAgency,
    Installer,
    Insurer,
    Manufacturer,
    Originator,
    Other,
    PropertyOwner,
    QualifyingAgency,
    Surety,
    TestLab,
}
