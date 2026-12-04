// LARAVEL-RUST-UPGRADE: replace with built-in soft deletes (withTrashed/onlyTrashed/restore)
// once laravel-rust ships them. laravel-rust 0.2.0 has no soft delete support, so
// these helpers are written by hand (spec §3.3, decision D10).

/// Give a `#[model]` with a `deleted_at: Option<Timestamp>` column soul's soft
/// delete behaviour. Query through `Model::active()` by default; plain
/// `Model::query()` also returns trashed rows, exactly like `with_trashed()`.
macro_rules! soft_deletes {
    ($model:ident) => {
        impl $model {
            /// Rows that are not soft deleted. Use this instead of `query()` by default.
            pub fn active() -> ::laravel::db::Builder<$model> {
                $model::query().filter($model::deleted_at.is_null())
            }

            pub fn only_trashed() -> ::laravel::db::Builder<$model> {
                $model::query().filter($model::deleted_at.is_not_null())
            }

            pub fn with_trashed() -> ::laravel::db::Builder<$model> {
                $model::query()
            }

            pub fn is_trashed(&self) -> bool {
                self.deleted_at.is_some()
            }

            /// Route model binding finds trashed rows too; soul's bindings answer them with a 404.
            pub fn untrashed(self) -> ::laravel::Result<Self> {
                if self.is_trashed() {
                    return Err(::laravel::abort(404));
                }

                Ok(self)
            }

            /// Like PHP's `SoftDeletes::delete()`: sets `deleted_at` and bumps `updated_at`.
            pub async fn soft_delete(&mut self) -> ::laravel::Result<()> {
                ::laravel::model::update!(self {
                    deleted_at: ::laravel::now()
                })
                .await
            }

            pub async fn restore(&mut self) -> ::laravel::Result<()> {
                ::laravel::model::update!(self {
                    deleted_at: None::<::laravel::time::Timestamp>
                })
                .await
            }

            /// Delete the row for good, like PHP's `forceDelete()`.
            pub async fn force_delete(self) -> ::laravel::Result<()> {
                self.delete().await
            }
        }
    };
}

pub(crate) use soft_deletes;
