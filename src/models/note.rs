use laravel::model::{Faker, HasMany, IntoCreate, MorphToMany, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{File, Tag, TaggableRelation};
use crate::support::soft_deletes::soft_deletes;

#[model]
pub struct Note {
    pub id: Uuid,
    pub name: Option<String>,
    pub link: Option<String>,
    pub link_summarize: Option<String>,
    pub description: Option<String>,
    #[default]
    pub is_public: bool,
    #[default]
    pub is_favorite: bool,
    #[default]
    pub is_pinned: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    #[default]
    pub link_summarize_failures: i64,

    #[morph_to_many(TaggableRelation::related)]
    pub tags: MorphToMany<Tag, TaggableRelation>,
    #[has_many(foreign_key = "related_id", filter = File::related_type.eq("note"))]
    pub files: HasMany<File>,
}

soft_deletes!(Note);

#[factory(Note)]
pub struct NoteFactory;

impl NoteFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Note> {
        create!(Note {
            name: fake.sentence(),
            is_public: fake.boolean(50),
        })
    }
}
