use laravel::model::{Faker, IntoCreate, MorphKey, MorphedByMany, create, factory, join_row, model, morph};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Note, Transaction};
use crate::support::soft_deletes::soft_deletes;

/// Models soul tags through `taggable_relations`. The morph names (`note`,
/// `transaction`) are the values PHP stored in `related_type`.
#[morph]
pub enum Taggable {
    Note(Note),
    Transaction(Transaction),
}

#[join_row(table = "taggable_relations")]
pub struct TaggableRelation {
    pub related: MorphKey<Taggable>,
    pub created_at: Timestamp,
}

/// Bound by its slug (`/tags/{tag}`), like soul's `getRouteKeyName()`.
#[model(route_key = "tag")]
pub struct Tag {
    pub id: Uuid,
    pub tag: String,
    pub name: Option<String>,
    pub color: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[morphed_by_many(TaggableRelation::related)]
    pub notes: MorphedByMany<Note>,
    #[morphed_by_many(TaggableRelation::related)]
    pub transactions: MorphedByMany<Transaction>,
}

soft_deletes!(Tag);

#[factory(Tag)]
pub struct TagFactory;

impl TagFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Tag> {
        create!(Tag {
            tag: fake.unique().word(),
            name: fake.word(),
        })
    }
}
