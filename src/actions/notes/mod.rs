//! soul's `App\Actions\Note\*` and the validation of its two note controllers (inventory §2).

pub mod summarize;

use std::collections::BTreeSet;

use laravel::db::Builder;
use laravel::http::UploadedFile;
use laravel::model::{create, update};
use laravel::str::Uuid;
use laravel::validation::{Field, RuleError, ValidationRule};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::actions::files::{self, FileJson};
use crate::models::{File, Note, Tag};

/// `POST /api/notes` (JSON or multipart).
#[laravel::input]
#[validate(anyone)]
pub struct StoreNote {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(url, max_length(2048))]
    pub link: Option<String>,
    pub description: Option<String>,
    pub is_public: Option<bool>,
    pub is_favorite: Option<bool>,
    pub is_pinned: Option<bool>,
    #[validate(each(exists(Tag::id)))]
    pub tag_ids: Option<Vec<Uuid>>,
    #[validate(max_items(10), max_kilobytes(10240))]
    pub files: Option<Vec<UploadedFile>>,
    pub metadata: Option<Map<String, Value>>,
}

/// `PUT|PATCH /api/notes/{note}`: a null or missing field keeps its value.
#[laravel::input]
#[validate(anyone)]
pub struct UpdateNote {
    #[validate(max_length(255))]
    pub name: Option<String>,
    #[validate(url, max_length(2048))]
    pub link: Option<String>,
    pub description: Option<String>,
    pub is_public: Option<bool>,
    pub is_favorite: Option<bool>,
    pub is_pinned: Option<bool>,
    #[validate(each(exists(Tag::id)))]
    pub tag_ids: Option<Vec<Uuid>>,
    #[validate(max_items(10), max_kilobytes(10240))]
    pub files: Option<Vec<UploadedFile>>,
    #[validate(FileIdList)]
    pub delete_file_ids: Option<Value>,
    pub metadata: Option<Map<String, Value>>,
}

/// The notebook's create form.
#[laravel::input]
#[validate(anyone)]
pub struct StoreNoteForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(url, max_length(2048))]
    pub link: Option<String>,
    #[validate(max_length(10000))]
    pub description: Option<String>,
    pub is_public: Option<bool>,
    pub is_favorite: Option<bool>,
    pub is_pinned: Option<bool>,
    #[validate(each(exists(Tag::id)))]
    pub tag_ids: Option<Vec<Uuid>>,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateNoteForm {
    #[validate(max_length(255))]
    pub name: Option<String>,
    #[validate(url, max_length(2048))]
    pub link: Option<String>,
    #[validate(max_length(10000))]
    pub description: Option<String>,
    pub is_public: Option<bool>,
    pub is_favorite: Option<bool>,
    pub is_pinned: Option<bool>,
    #[validate(each(exists(Tag::id)))]
    pub tag_ids: Option<Vec<Uuid>>,
}

/// fariz.dev sends `delete_file_ids` as a JSON-encoded string inside multipart forms, other
/// clients as a real array; both are a list of IDs.
pub struct FileIdList;

impl ValidationRule for FileIdList {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let valid = match field.value {
            None => true,
            Some(value) => match (value.as_array(), value.as_str()) {
                (Some(items), _) => items.iter().all(|item| item.as_str().is_some()),
                (None, Some(text)) => file_ids(&Value::String(text.to_owned())).is_some(),
                (None, None) => false,
            },
        };
        if valid {
            Ok(())
        } else {
            Err(field.reject("The :attribute field must be an array."))
        }
    }
}

/// The IDs in a `delete_file_ids` value, or `None` when it isn't a list of strings.
pub fn file_ids(value: &Value) -> Option<Vec<String>> {
    let list = match value {
        Value::String(text) => serde_json::from_str::<Value>(text).ok()?,
        other => other.clone(),
    };

    list.as_array()?
        .iter()
        .map(|id| id.as_str().map(str::to_owned))
        .collect()
}

/// What creating or updating a note writes; `None` keeps the current value.
#[derive(Debug, Default)]
pub struct NoteData {
    pub name: Option<String>,
    pub link: Option<String>,
    pub description: Option<String>,
    pub is_public: Option<bool>,
    pub is_favorite: Option<bool>,
    pub is_pinned: Option<bool>,
    pub tag_ids: Option<Vec<Uuid>>,
}

/// Files attached to the request, stored after the note is saved.
#[derive(Debug, Default)]
pub struct Attachments {
    pub files: Vec<UploadedFile>,
    pub metadata: Option<Value>,
    pub delete_file_ids: Vec<String>,
}

impl StoreNote {
    pub fn into_parts(self) -> (NoteData, Attachments) {
        let data = NoteData {
            name: Some(self.name),
            link: self.link,
            description: self.description,
            is_public: self.is_public,
            is_favorite: self.is_favorite,
            is_pinned: self.is_pinned,
            tag_ids: self.tag_ids,
        };
        let attachments = Attachments {
            files: self.files.unwrap_or_default(),
            metadata: self.metadata.map(Value::Object),
            delete_file_ids: Vec::new(),
        };

        (data, attachments)
    }
}

impl UpdateNote {
    pub fn into_parts(self) -> (NoteData, Attachments) {
        let data = NoteData {
            name: self.name,
            link: self.link,
            description: self.description,
            is_public: self.is_public,
            is_favorite: self.is_favorite,
            is_pinned: self.is_pinned,
            tag_ids: self.tag_ids,
        };
        let attachments = Attachments {
            files: self.files.unwrap_or_default(),
            metadata: self.metadata.map(Value::Object),
            delete_file_ids: self.delete_file_ids.as_ref().and_then(file_ids).unwrap_or_default(),
        };

        (data, attachments)
    }
}

impl From<StoreNoteForm> for NoteData {
    fn from(form: StoreNoteForm) -> Self {
        Self {
            name: Some(form.name),
            link: form.link,
            description: form.description,
            is_public: form.is_public,
            is_favorite: form.is_favorite,
            is_pinned: form.is_pinned,
            tag_ids: form.tag_ids,
        }
    }
}

impl From<UpdateNoteForm> for NoteData {
    fn from(form: UpdateNoteForm) -> Self {
        Self {
            name: form.name,
            link: form.link,
            description: form.description,
            is_public: form.is_public,
            is_favorite: form.is_favorite,
            is_pinned: form.is_pinned,
            tag_ids: form.tag_ids,
        }
    }
}

/// A tag as soul's `belongsToMany` serialized it, with its pivot row.
#[derive(Debug, Serialize)]
pub struct NoteTag {
    #[serde(flatten)]
    pub tag: Tag,
    pub pivot: Pivot,
}

#[derive(Debug, Serialize)]
pub struct Pivot {
    pub related_id: Uuid,
    pub tag_id: Uuid,
}

/// A note's columns plus whichever of `tags` and `files` were loaded.
#[derive(Debug, Serialize)]
pub struct NoteJson {
    #[serde(flatten)]
    pub note: Note,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<NoteTag>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<FileJson>>,
}

impl NoteJson {
    /// Files get an hour-long presigned URL, like soul's `FileHelper::attachPresignedUrls`.
    pub async fn new(note: Note) -> Self {
        let tags = note.tags.try_loaded().map(|tags| {
            tags.iter()
                .map(|tag| NoteTag {
                    tag: tag.model.clone(),
                    pivot: Pivot {
                        related_id: note.id,
                        tag_id: tag.id,
                    },
                })
                .collect()
        });
        let files = match note.files.try_loaded() {
            Some(loaded) => Some(files::json_all(loaded.to_vec()).await),
            None => None,
        };

        Self {
            note: note.without_relations(),
            tags,
            files,
        }
    }

    pub async fn all(notes: Vec<Note>) -> Vec<Self> {
        let mut json = Vec::with_capacity(notes.len());
        for note in notes {
            json.push(Self::new(note).await);
        }

        json
    }
}

/// soul's `{page, limit, total, totalPages}`.
#[derive(Debug, Serialize)]
pub struct Pagination {
    pub page: u64,
    pub limit: u64,
    pub total: u64,
    #[serde(rename = "totalPages")]
    pub total_pages: u64,
}

impl<T> From<&laravel::pagination::Paginator<T>> for Pagination {
    fn from(page: &laravel::pagination::Paginator<T>) -> Self {
        Self {
            page: page.current_page(),
            limit: page.per_page(),
            total: page.total(),
            total_pages: page.last_page(),
        }
    }
}

/// Query string flags read like PHP's `$request->boolean()`.
pub fn php_boolean(value: &str) -> bool {
    matches!(value.to_ascii_lowercase().as_str(), "1" | "true" | "on" | "yes")
}

/// soul's `$request->input('limit', 10)` handed to `paginate()`, where `0` means the model's 15.
pub fn per_page(limit: Option<&str>) -> u64 {
    match limit.map(|limit| limit.trim().parse::<u64>()) {
        Some(Ok(0)) => 15,
        Some(Ok(limit)) => limit,
        _ => 10,
    }
}

/// Tag IDs from a query string; values that aren't UUIDs can't match a tag.
pub fn tag_ids(list: &str) -> Vec<Uuid> {
    list.split(',').filter_map(|id| id.trim().parse().ok()).collect()
}

pub fn search(query: Builder<Note>, search: Option<&str>, columns: &[&str]) -> Builder<Note> {
    let Some(search) = search else {
        return query;
    };
    let pattern = format!("%{}%", search.to_lowercase());
    let matches = columns
        .iter()
        .map(|column| match *column {
            "link" => Note::link.like(pattern.clone()),
            "description" => Note::description.like(pattern.clone()),
            _ => Note::name.like(pattern.clone()),
        })
        .reduce(|matches, condition| matches | condition)
        .expect("at least one column");

    query.filter(matches)
}

pub fn with_tag(query: Builder<Note>, tag: Option<&str>) -> Builder<Note> {
    match tag {
        Some(tag) => query.has_where(Note::tags, Tag::id.is_in(tag_ids(tag))),
        None => query,
    }
}

/// Pinned notes first, then `sort_by` (`created_at`, `updated_at` or `name`) in `sort_order`.
pub fn sorted(query: Builder<Note>, sort_by: &str, ascending: bool) -> Builder<Note> {
    let query = query.order_by(Note::is_pinned.desc());
    let query = match (sort_by, ascending) {
        ("updated_at", true) => query.order_by(Note::updated_at),
        ("updated_at", false) => query.order_by(Note::updated_at.desc()),
        ("name", true) => query.order_by(Note::name),
        ("name", false) => query.order_by(Note::name.desc()),
        ("created_at", true) => query.order_by(Note::created_at),
        _ => query.order_by(Note::created_at.desc()),
    };

    query.order_by(Note::id.desc())
}

/// Reload a note with its tags and files.
pub async fn fresh(note_id: Uuid) -> laravel::Result<Note> {
    Note::query()
        .with((Note::tags, Note::files))
        .find_or_fail(note_id)
        .await
}

/// soul's `CreateNote`: a link another note already summarized reuses that summary; a public
/// note with a new link is summarized in the background.
pub async fn create(data: NoteData, attachments: Attachments) -> laravel::Result<Note> {
    let link = data.link.filter(|link| !link.is_empty());
    let link_summarize = match &link {
        Some(link) => existing_summary(link, None).await?,
        None => None,
    };

    let note = create!(Note {
        name: data.name,
        link: link.clone(),
        link_summarize: link_summarize,
        description: data.description,
        is_public: data.is_public.unwrap_or(false),
        is_favorite: data.is_favorite.unwrap_or(false),
        is_pinned: data.is_pinned.unwrap_or(false),
    })
    .await?;

    if note.link.is_some() && note.link_summarize.is_none() && note.is_public {
        summarize::dispatch(&note).await?;
    }
    if let Some(tag_ids) = data.tag_ids {
        sync_tags(&note, tag_ids).await?;
    }
    upload_files(&note, &attachments).await;

    fresh(note.id).await
}

/// soul's `UpdateNote`: a changed link resets the failure count and either reuses another
/// note's summary or clears it and, for a public note, summarizes it again.
pub async fn update(mut note: Note, data: NoteData, attachments: Attachments) -> laravel::Result<Note> {
    let new_link = data.link.filter(|link| !link.is_empty());
    let link_changed = new_link.is_some() && new_link != note.link;

    let summary = match new_link.as_deref().filter(|_| link_changed) {
        Some(link) => existing_summary(link, Some(note.id)).await?,
        None => None,
    };
    let is_public = data.is_public.unwrap_or(note.is_public);
    let is_favorite = data.is_favorite.unwrap_or(note.is_favorite);
    let is_pinned = data.is_pinned.unwrap_or(note.is_pinned);

    let mut changes = note
        .update()
        .is_public(is_public)
        .is_favorite(is_favorite)
        .is_pinned(is_pinned);
    if let Some(name) = data.name {
        changes = changes.name(Some(name));
    }
    if let Some(description) = data.description {
        changes = changes.description(Some(description));
    }
    if let Some(link) = new_link.filter(|_| link_changed) {
        changes = changes
            .link(Some(link))
            .link_summarize(summary)
            .link_summarize_failures(0);
    }
    changes.await?;
    note.refresh().await?;

    if link_changed && note.link_summarize.is_none() && note.is_public {
        summarize::dispatch(&note).await?;
    }
    if let Some(tag_ids) = data.tag_ids {
        sync_tags(&note, tag_ids).await?;
    }
    delete_files(&note, &attachments.delete_file_ids).await;
    upload_files(&note, &attachments).await;

    fresh(note.id).await
}

pub async fn toggle_pin(mut note: Note) -> laravel::Result<Note> {
    let pinned = !note.is_pinned;
    update!(note { is_pinned: pinned }).await?;

    Ok(note)
}

/// Clear the summary and queue a new one, unless one is already queued.
pub async fn regenerate_summary(mut note: Note) -> laravel::Result<()> {
    if summarize::is_pending(note.id).await? {
        return Ok(());
    }

    update!(note {
        link_summarize: None::<String>
    })
    .await?;
    summarize::dispatch(&note).await
}

/// Force delete: S3 objects, file rows and tag links go with the note.
pub async fn delete_permanently(note: Note) -> laravel::Result<usize> {
    let files = note.files().get().await?;
    let deleted_files_count = delete_each(files).await;
    note.tags().sync(Vec::<Uuid>::new()).await?;
    note.force_delete().await?;

    Ok(deleted_files_count)
}

async fn existing_summary(link: &str, except: Option<Uuid>) -> laravel::Result<Option<String>> {
    let mut query = Note::active().filter(Note::link.eq(link) & Note::link_summarize.is_not_null());
    if let Some(id) = except {
        query = query.filter(Note::id.ne(id));
    }

    Ok(query.first().await?.and_then(|note| note.link_summarize))
}

async fn sync_tags(note: &Note, tag_ids: Vec<Uuid>) -> laravel::Result<()> {
    let tag_ids: BTreeSet<Uuid> = tag_ids.into_iter().collect();
    note.tags().sync(tag_ids.into_iter().collect::<Vec<_>>()).await?;

    Ok(())
}

/// Like soul, a file that fails to upload is logged and skipped rather than failing the note.
async fn upload_files(note: &Note, attachments: &Attachments) {
    for upload in &attachments.files {
        if let Err(error) = files::upload(upload, "note", note.id, attachments.metadata.clone()).await {
            tracing::error!(note_id = %note.id, %error, "Failed to upload file");
        }
    }
}

/// Only this note's files can be deleted through it.
async fn delete_files(note: &Note, ids: &[String]) {
    let ids: Vec<Uuid> = ids.iter().filter_map(|id| id.parse().ok()).collect();
    if ids.is_empty() {
        return;
    }

    match note.files().filter(File::id.is_in(ids)).get().await {
        Ok(files) => {
            delete_each(files).await;
        }
        Err(error) => tracing::error!(note_id = %note.id, %error, "Failed to load files to delete"),
    }
}

async fn delete_each(files: Vec<File>) -> usize {
    let mut deleted = 0;
    for file in files {
        let file_id = file.id;
        match files::delete(file).await {
            Ok(()) => deleted += 1,
            Err(error) => tracing::error!(%file_id, %error, "Failed to delete file"),
        }
    }

    deleted
}

/// soul's `CheckLink`: notes with exactly this link first, then notes on the same host or
/// root domain.
pub async fn check_link(url: &str) -> laravel::Result<LinkCheck> {
    let Some(host) = host_of(url) else {
        return Ok(LinkCheck::default());
    };

    let notes = Note::active()
        .filter(Note::link.is_not_null() & Note::link.ne(""))
        .filter(Note::link.eq(url) | Note::link.like(format!("%://{host}/%")) | Note::link.like(format!("%://{host}")))
        .get()
        .await?;

    let (mut exact, mut domain) = (Vec::new(), Vec::new());
    for note in notes {
        let link = note.link.clone().unwrap_or_default();
        if link == url {
            exact.push(LinkMatch::new(note, "exact"));
        } else if host_of(&link).is_some_and(|other| other == host || same_root_domain(&host, &other)) {
            domain.push(LinkMatch::new(note, "domain"));
        }
    }

    exact.append(&mut domain);
    Ok(LinkCheck {
        exists: !exact.is_empty(),
        matches: exact,
    })
}

#[derive(Debug, Default, Serialize)]
pub struct LinkCheck {
    pub exists: bool,
    pub matches: Vec<LinkMatch>,
}

#[derive(Debug, Serialize)]
pub struct LinkMatch {
    pub id: Uuid,
    pub name: Option<String>,
    pub link: Option<String>,
    pub match_type: &'static str,
}

impl LinkMatch {
    fn new(note: Note, match_type: &'static str) -> Self {
        Self {
            id: note.id,
            name: note.name,
            link: note.link,
            match_type,
        }
    }
}

fn host_of(url: &str) -> Option<String> {
    url::Url::parse(url).ok()?.host_str().map(str::to_owned)
}

/// soul compares the last two labels, after dropping `www.`.
fn same_root_domain(first: &str, second: &str) -> bool {
    let root = |host: &str| {
        let host = host.strip_prefix("www.").unwrap_or(host);
        let labels: Vec<&str> = host.split('.').collect();
        labels[labels.len().saturating_sub(2)..].join(".")
    };

    root(first) == root(second)
}
