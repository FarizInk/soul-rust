use laravel::model::{Faker, IntoCreate, MorphToMany, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Tag, TaggableRelation};
use crate::support::soft_deletes::soft_deletes;

#[model]
pub struct Transaction {
    pub id: Uuid,
    /// `income` or `expense`. Named `kind` in Rust because `type` is a keyword.
    #[column("type")]
    #[serde(rename = "type")]
    pub kind: String,
    pub amount: i64,
    pub description: Option<String>,
    pub transaction_date: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[morph_to_many(TaggableRelation::related)]
    pub tags: MorphToMany<Tag, TaggableRelation>,
}

soft_deletes!(Transaction);

#[factory(Transaction)]
pub struct TransactionFactory;

impl TransactionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Transaction> {
        create!(Transaction {
            kind: "expense",
            amount: fake.number(1_000_i64..=500_000),
            description: fake.sentence(),
            transaction_date: laravel::now(),
        })
    }
}
