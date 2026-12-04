# Behaviour inventory: Laravel app at /home/fariz/projects/fariz/soul

All paths below are relative to `/home/fariz/projects/fariz/soul`.

## 0. Routing basics (read first)

- **Only the YALR route classes are live.** `bootstrap/app.php` calls `withRouting(commands:, health:'/up')` with no `web:` or `api:` argument. So `routes/web.php`, `routes/api.php` and `routes/settings.php` are never loaded. The live route list (confirmed with `php artisan route:list`) comes from `config/routes.php` → `app/Http/Routes/*.php`. Differences in the dead files:
  - `/` renders `Home` there; the live route renders `Index`.
  - The dead `api.php` has `api/drawings` behind `auth.orApiKey`. The live drawings API is web session only.
  - The dead files lack toggle-pin, summarize, links and search routes.
- **YALR groups:**
  - `web`: `web` middleware, no prefix.
  - `api`: `api` middleware, prefix `/api`. The api group is only `SubstituteBindings`: no session, no throttle, no statefulApi. So "session auth" inside `AuthOrApiKey` never fires on `/api/*`. Only Bearer tokens work there.
  - `edge`: no middleware at all. Only global middleware runs (TrustProxies, HandleCors, maintenance mode, post-size check, TrimStrings, ConvertEmptyStringsToNull).
- **Web middleware additions:** `HandleAppearance`, `HandleInertiaRequests`, `AddLinkHeadersForPreloadedAssets`. Cookies `appearance` and `sidebar_state` are excluded from encryption.
- **Exception rendering is the default** (`withExceptions` is empty). Errors come back as JSON only when the request `expectsJson()`, i.e. sends `Accept: application/json`.
  - Without that header, a 422 validation failure becomes a 302 redirect, and 404/500 come back as HTML.
  - JSON 422 shape: `{message, errors:{field:[...]}}`.
  - 404 from model binding: `{message:"No query results for model [App\\Models\\X] id"}`.
- **Data is single-tenant.** Notes, tags, transactions, files and shortlinks have no `user_id`; any authenticated user or key sees and edits everything. Only drawings and API keys belong to a user.
- **App timezone** is hard-coded `UTC` (`config/app.php:68`). Dates serialise as ISO `Y-m-d\TH:i:s.000000Z`. The default Laravel paginator uses `?page=`.
- **Vendor routes** that must also exist:
  - Fortify: `GET/POST /login`, `POST /logout`, `/two-factor-challenge`, `/user/confirm-password`, `/user/confirmed-password-status`, `/user/two-factor-*`, `/email/verify*`, `/email/verification-notification`.
  - `/sanctum/csrf-cookie`, `/up`, `/docs` (Scribe), `/scalar`, `/storage/{path}`.
  - Filament admin under `/filament/*` (ignored here).

## 1. Auth, middleware and shared props

**Web login (Fortify)** — `config/fortify.php`, `app/Providers/FortifyServiceProvider.php`
- Guard `web`, username `email`, `lowercase_usernames=true`, home `/dashboard`.
- Features: `emailVerification` and `twoFactorAuthentication(confirm: true, confirmPassword: true)`. Registration and password reset are disabled (tests: "registration screen is not available", "users cannot register").
- Views (Inertia):
  - `auth/Login {canRegister, status}`
  - `auth/VerifyEmail {status}`
  - `auth/TwoFactorChallenge`
  - `auth/ConfirmPassword`
  - `auth/Register` is configured but the page doesn't exist.
- Rate limits: `login` is 5/min keyed `lower(email)|ip`. `two-factor` is 5/min keyed on session `login.id`.
- `LoginResponse`: when `wantsJson()` and there is no `X-Inertia` header → `{"two_factor":false}`; otherwise `redirect()->intended('/dashboard')`. `TwoFactorLoginResponse` is the same, but the JSON branch is an empty 204.
- Remember-me sets the long-lived recaller cookie (tested).
- `User` does **not** implement `MustVerifyEmail`, so `verified` middleware always passes.
- Production password rule (`AppServiceProvider`): min 12, mixed case, letters, numbers, symbols, `uncompromised()`. Outside production there is no default rule.

**API token login** — `Api\AuthController`
- `POST /api/login`, public.
  - Validation: `email: required|email`, `password: required|string|min:8`.
  - Bad credentials → 401 `{message:"Invalid credentials"}`.
  - Success → creates a Sanctum token named `api-token` and returns `{token:"<id>|<plain>", token_type:"Bearer", expires_in:43200, user:{id,name,email,is_admin}}`.
  - `config/sanctum.php` has `expiration => null`, so tokens never actually expire despite `expires_in`.
- `POST /api/logout` (`auth.orApiKey`): deletes the current Sanctum token if there is one → `{message:"Logged out successfully"}`. Tested: "api logout revokes the sanctum token".
- `GET /api/me` (`auth.orApiKey`): returns the serialised User (password, 2FA secrets and remember_token hidden).

**`AuthOrApiKey`** (alias `auth.orApiKey`)
- Order: session check (always false on `/api`) → Bearer token.
- Missing token → 401 `{message:"Authentication required."}`.
- Tries a Sanctum `PersonalAccessToken::findToken` first. On a hit it sets `last_used_at` and logs the user in. It does **not** check `expires_at`.
- Otherwise tries an API key: `sha256(token)` matched against `api_keys.key` with `revoked_at IS NULL`.
  - Not found → 401 `{message:"Invalid API key."}`.
  - The "API key has been revoked." branch can't be reached, because `findByKey` already filters out revoked keys.
  - On a hit, `markAsUsed()` sets `last_used_at`.

**`OptionalAuth`**
- Same token lookup, but it never fails.
- Sanctum tokens: skipped when `expires_at` is in the past.
- API keys: skipped when revoked.
- Any exception is swallowed and the request continues as a guest. An invalid token means guest, not 401.

**`IsAdmin`**
- Fails when there is no user or `!is_admin`.
- JSON requests → 403 `{success:false, error:{code:"FORBIDDEN", message:"Admin access required"}}`.
- Otherwise → `abort(403,'Admin access required.')`.

**`HandleInertiaRequests::share`** — root view `app`
- Props: `name` (config `app.name`), `auth.user` (full User model: `id, name, email, email_verified_at, two_factor_confirmed_at, created_at, updated_at, is_admin, role`), `sidebarOpen`, plus the parent's `errors`.
- `sidebarOpen` is `!hasCookie('sidebar_state') || cookie === 'true'`.
- `flash` contains `{result, success, error, newKey, summary}`, all taken from the session flash.

**`HandleAppearance`**
- `View::share('appearance', cookie('appearance') ?? 'system')`.
- Nothing uses it: `app.blade.php` themes from `localStorage.theme` (default dark), and no frontend code writes the `appearance` or `sidebar_state` cookies. Both are vestigial.

**API keys** — `Web\ApiKeyController`, `auth` only
- `GET /api-keys` → Inertia `api-keys/index {apiKeys:[{id, name, key_prefix: prefix+'...'+last4(hashed key), last_used_at: diffForHumans|null, revoked_at, created_at:'d M Y'}]}`, newest first, current user only.
  - The "last 4" are the last 4 characters of the **sha256 hash**, not of the plain key.
- `POST /api-keys`
  - Validation: `name: required|string|max:255`.
  - Key format: `'sk_live_'.Str::random(40)`. Stored as `key=sha256(plain)`, `key_prefix=first 12 chars` (`sk_live_xxxx`).
  - Redirects back with flash `newKey={id, name, key:<plain>}`. This is the only time the plain key is shown.
- `DELETE /api-keys/{id}`: scoped to the user's own keys (`findOrFail`, so 404 for someone else's key). Soft revoke by setting `revoked_at=now()` → flash `success:"API key revoked."`.

**CORS**
- There is no `config/cors.php`, so the framework defaults apply: `paths ['api/*','sanctum/csrf-cookie']`, all origins, methods and headers allowed, `supports_credentials=false`, `max_age 0`.
- So the fariz.dev SPA using Bearer tokens works on `/api/*`.
- `/s/*`, `/files/*` and the web routes get no CORS headers.

## 2. Notes

**Model** (`app/Models/Note.php`)
- UUID primary key, SoftDeletes.
- Fields: `id, name, link (text), link_summarize (text), description (text), is_public (DB default true, but creation sets false), is_favorite, is_pinned, created_at, updated_at, deleted_at`.
- `tags`: belongsToMany through `taggable_relations(related_id, tag_id)`. The relation does **not** filter `related_type`. Serialised tags include `pivot:{related_id, tag_id}`.
- `files`: hasMany File on `related_id` where `related_type='note'`.

**API endpoints** (`Api\NoteController`)

| Method / path | Middleware | Behaviour |
|---|---|---|
| GET `/api/notes` | OptionalAuth | `GetNotes` (below) |
| GET `/api/notes/{note}` | OptionalAuth; param regex `^(?!deleted$)[^/]+$` | `GetNote` |
| POST `/api/notes/check-link` | auth.orApiKey | `CheckLink` |
| POST `/api/notes` | auth.orApiKey | `CreateNote` → 201 |
| GET `/api/notes/deleted` | auth.orApiKey | `GetDeletedNotes` |
| PUT/PATCH `/api/notes/{note}` | auth.orApiKey | `UpdateNote` |
| PATCH `/api/notes/{note}/toggle-pin` | auth.orApiKey | flips `is_pinned` → `{success, data: note.fresh()}` (no relations loaded) |
| DELETE `/api/notes/{note}` | auth.orApiKey | `DeleteNote` |
| POST `/api/notes/{noteId}/restore` | auth.orApiKey | `RestoreNote` |
| DELETE `/api/notes/{noteId}/permanent` | auth.orApiKey | `PermanentlyDeleteNote` |
| POST `/api/notes/{note}/regenerate-summarize` | auth.orApiKey | `RegenerateNoteSummarize` (runs synchronously) |
| GET `/api/notes/{note}/files` | auth.orApiKey | `FileController@indexForNote` |

- `{note}` binding is by UUID and excludes trashed notes (404). Restore and permanent delete use `withTrashed()->findOrFail` (404 when missing). Restoring a note that isn't trashed is a harmless no-op.

**Response shapes**
- List (index and deleted): `{success:true, data:{notes:[...], pagination:{page, limit, total, totalPages}}}`.
- Single note: `{success:true, data: note.toArray()}`, with tags and files.
  - Each file carries `presigned_url` and has the `s3_*` fields removed (`Actions/Note/FileHelper::attachPresignedUrls`, `temporaryUrl` valid 3600 s, `null` on error).
  - `show` adds `summarize_status`.
- Guest asking for a private note → 403 `{success:false, error:{code:"FORBIDDEN", message:"This note is not public. Admin access required."}}`.
- Destroy → `{success, data:{id, deleted:true, message:"Note deleted successfully with N files.", deleted_files_count}}`.
- Permanent delete → `{success, data:{id, deleted:true, permanent:true, message:"Note permanently deleted", deleted_files_count}}`.
- Regenerate on a note without a link → 400 `{success:false, error:{code:"NO_LINK", message:"This note has no link to summarize."}}`.
- Check-link → `{success:true, data:{exists:bool, matches:[{id, name, link, match_type:'exact'|'domain'}]}}`.

**Validation** (API)
- store: `name required|string|max:255`, `link nullable|url|max:2048`, `description nullable|string`, `is_public / is_favorite / is_pinned nullable|boolean`, `tag_ids nullable|array`, `tag_ids.* string`, `files nullable|array|max:10`, `files.* file|max:10240` (KB), `metadata nullable|array`.
- update: the same rules with `name nullable`, plus `delete_file_ids nullable|array`, `delete_file_ids.* string`.
- check-link: `url required|url`.

**`GetNotes`** (`app/Actions/Note/GetNotes.php`)
- Guests are forced to `is_public=true`.
- `search`: LIKE `%lower(search)%` on name OR link OR description.
- `is_public` filter is honoured only when authenticated. `is_favorite` and `is_pinned` are honoured for everyone. These use `$request->boolean()`, which accepts `1/true/on/yes`.
- `tag=<tag uuid>`.
- Authenticated only: `include_tags=a,b` (has any of them) and `exclude_tags=a,b` (has none of them).
- Ordering: always `is_pinned desc` first, then `sort_by ∈ {created_at, updated_at, name}` with `sort_order` passed straight through (default `created_at desc`). Any other `sort_by` falls back to `created_at desc`.
- `limit` defaults to 10 and has no upper cap.

**`GetDeletedNotes`**: `onlyTrashed`, the same `search` and `tag` filters, ordered `deleted_at desc`, `limit` 10.

**`GetNote`**: a guest plus a private note → `AccessDenied`. Loads tags and files.

**`CheckLink`** (`app/Actions/Note/CheckLink.php`)
- Takes the host from `parse_url`. SQL selects notes where `link = url`, `link LIKE '%://host/%'`, or `link LIKE '%://host'`.
- Results are then grouped as exact matches first, then domain matches. A domain match needs the same host or the same "root" (last two labels after stripping `www.`).
- Trashed notes are excluded.

**`CreateNote`**
1. Uses a new UUID. `is_public`, `is_favorite` and `is_pinned` default to false.
2. If `link` is set and another non-trashed note has the exact same link with a `link_summarize`, that summary is copied.
3. Saves the note.
4. Dispatches `SummarizeLinkJob(noteId, link)` **only if** there is a link, no copied summary, and `is_public`. Private notes are never auto-summarised.
5. Tag sync: deletes `taggable_relations` rows with `related_type='note'` for the note, then inserts `{tag_id, related_type:'note', related_id, created_at}`. Tag ids are not checked for existence (there is an FK on `tag_id`).
6. Files go to the `s3` disk at key `note/Y/m/d/{slug(basename)}-{time()}.{ext}`. A HeadObject call with a fresh S3Client (no custom endpoint!) tries to fetch ETag and location; on failure, `s3_location` = bucket and `s3_etag` = ''.
7. A File row is created with `related_type='note'`, `upload_source='api'`, `metadata` = the request's `metadata` array. Upload failures are logged and skipped (the note is still created).

**`UpdateNote`**
- Partial update: a null or missing field keeps the old value, so you can't clear `description` or `link` to null via the API.
- The link counts as changed when `link` is present and differs from the current value. Then:
  - copy a summary from another note with the same link (excluding this note), or
  - set `link_summarize=null` and dispatch the job if `is_public`.
- `tag_ids` present (an empty array included) → full resync.
- `delete_file_ids`: only files of this note are deleted, both from S3 and the DB.
- New files are appended.

**`DeleteNote`** (API destroy)
- **Hard-deletes all attached files from S3 and the DB, and deletes the tag relations**, then soft-deletes the note.
- So an API restore brings back a note with no files and no tags.
- The web destroy, by contrast, only calls `$note->delete()` and keeps files and tags. This difference is a real behaviour to reproduce or to decide on.

**`PermanentlyDeleteNote`**: same cleanup as `DeleteNote`, then `forceDelete`.

**`RegenerateNoteSummarize`**: sets `link_summarize=null` and saves, then calls `SummarizerService::summarizeUrl` **synchronously** (could take 10+ minutes in the worst case). Saves the summary on success. Runs regardless of `is_public`.

**`GetNoteSummarizeStatus`**
- `null` when there is no link; `'done'` when `link_summarize` is set.
- `'pending'` when a row exists in the `jobs` table whose payload LIKEs both `%SummarizeLinkJob%` and `%{note id}%`.
- Otherwise `'idle'`.
- This depends on the database queue driver. Failed jobs count as idle.

**`SummarizeLinkJob`** (`app/Jobs/SummarizeLinkJob.php`)
- `tries=3`, `backoff=60`, `timeout=1800`.
- Note missing → logs a warning and returns.
- Success → `link_summarize = summary`.
- No result → throws `RuntimeException` so the queue retries.
- It uses the URL captured at dispatch time, not the note's current link, so a stale summary is possible.

**Schedule**: `notes:summarize-pending` runs every 15 minutes, `withoutOverlapping` (`app/Console/Commands/SummarizePendingNotes.php`). It picks notes with a non-empty link, `link_summarize` null and `is_public=true`, oldest first, skips any already queued (same jobs-table LIKE check), and dispatches the rest.

**Web endpoints** (`Web\NoteController`, `auth`)

| Route | Behaviour |
|---|---|
| GET `/notes` | Inertia `notes/index` with the notebook props (below) and `note=null`, `summarize_status=null` |
| GET `/notes/{note}` | same page with `note` (tags, files with presigned URLs) and `summarize_status` |
| GET `/notes/create` | `notes/create {allTags}` (not sorted) |
| GET `/notes/{note}/edit` | `notes/edit {note (tags, files presigned), allTags}` |
| POST `/notes` | create, then redirect to `notes.show` with flash success "Note created." |
| PUT `/notes/{note}` | update, then redirect to `notes.show` with "Note saved." |
| PATCH `/notes/{note}/toggle-pin` | redirect back with "Note pinned." or "Note unpinned." |
| POST `/notes/{note}/summarize` | no link → error "This note has no link to summarize."; status pending → success "Summarization is already in progress." (no dispatch); otherwise dispatch the job (regardless of `is_public`) → "Summarization started." Always redirects to `notes.show` |
| DELETE `/notes/{note}` | soft delete only → redirect to `notes.index` with "Note deleted successfully." |

- Notebook props:
  - `notes`, `pagination{page, limit, total, totalPages}`.
  - `filters{search, is_public, is_favorite, tag, sort_by, sort_order}`.
  - `allTags`: `[id, tag, name, color]` ordered by name.
- Web validation is the same as the API but with `description max:10000` and no files, `delete_file_ids` or `metadata`.
- **`ListNotes`** (web list, `app/Actions/Note/ListNotes.php`) differs from `GetNotes`:
  - 30 per page, `withQueryString`.
  - `search` matches name and description only (not link).
  - `is_public` and `is_favorite` are true only when the value is exactly the string `'true'`.
  - `sort_order` is `'asc'` only when exactly `'asc'`, otherwise desc. A non-whitelisted `sort_by` → `created_at desc`. Pinned notes come first.
  - Loads tags only (no files).

**Tests to mirror**: `NoteApiTest`, `NotebookTest`, `NoteWebTest`, `NoteSummarizeStatusTest`, `NoteSummarizeTriggerTest`. They cover:
- guests see only public notes; guest 403 on a private note; 401 for writes;
- filters for search, is_public, is_favorite, is_pinned; pinned notes first; toggle-pin;
- files on create and update, and `delete_file_ids` (these need S3);
- `summarize_status` on show;
- auto-summarise only public notes; the pending command only dispatches public notes;
- summarize route: dispatch, skip when pending, and no link.

## 3. Tags

**Model**
- UUID primary key, **SoftDeletes**, route key `tag` (the slug column; unique in the DB).
- Fields: `id, tag, name, color, created_at, updated_at, deleted_at`.
- `notes()`: belongsToMany via `taggable_relations` with `where related_type='note'`.
- `transactions()`: the same with `'transaction'`.

**Pivot `taggable_relations`**
- Columns: `tag_id` (uuid, FK cascade), `related_type`, `related_id` (uuid), `created_at`.
- Composite primary key `(tag_id, related_type, related_id)`. No `updated_at`.

**API** (`auth.orApiKey`, apiResource `api/tags`, names `api.tags.*`)
- `GET /api/tags` → the **raw Laravel paginator JSON**: `{current_page, data, first_page_url, from, last_page, last_page_url, links, next_page_url, path, per_page, prev_page_url, to, total}`. Each item includes `notes_count`.
  - Params: `search` (`name LIKE` OR `tag LIKE` — note the `orWhere` isn't grouped), `order_by ∈ {name, created_at, tag, notes_count}` (default `created_at`), `order_direction` (`asc` only when exactly `asc`), `limit` (default 10).
  - `notes_count` excludes trashed notes.
- `POST /api/tags` → 201 with the raw tag JSON.
  - Validation: `tag required|string|max:50|unique:tags,tag`, `name nullable|string|max:255`, `color nullable|hex_color|max:7`.
- `GET /api/tags/{tag}` → raw tag JSON (no notes).
- `PUT|PATCH /api/tags/{tag}`
  - Validation: `tag nullable|string|max:50|unique:tags,tag,{id}`, `name nullable|string|max:255`, `color nullable|hex_color|max:7`.
  - `UpdateTag` drops null values (partial update) and returns `fresh()`.
- `DELETE /api/tags/{tag}` → 204 with body `null`.

**`DeleteTag`** (`app/Actions/Tag/DeleteTag.php`)
- `$tag->notes()->detach()`: detach ignores the relation's `where`, so it removes **all** `taggable_relations` rows for that tag, transactions included.
- Then deletes `'event'` relations (now redundant) and soft-deletes the tag.
- Test: "deleting a tag from the web app soft deletes it".
- The `unique:tags,tag` rule still counts soft-deleted rows, so you can't recreate a deleted slug.

**Web** (`auth`)
- `GET /tags` → `tags/index {tags (collection, not paginated), filters{search, order_by, order_direction}}`. Defaults are `order_by=notes_count`, `order_direction=desc`.
- `GET /tags/create` → redirect to `/tags?new=1`.
- `GET /tags/{tag}` → redirect to `/notes?tag={id}`.
- `GET /tags/{tag}/edit` → redirect to `/tags?edit={tag slug}`.
- `POST /tags`
  - Validation: `tag required|string|max:50|unique`, `name required|string|max:255`, `color required|string|max:7|regex:/^#[0-9A-Fa-f]{6}$/`.
  - → `tags.index` with "Tag created successfully."
- `PUT /tags/{tag}`: the same rules without `required` → "Tag updated successfully."
- `DELETE /tags/{tag}` → "Tag deleted successfully."

**Tests**: `TagApiTest` (CRUD, 401s, unique, unique except self, max length, hex colour) and `TagManagerTest` (redirects, sort by `notes_count`, a bad direction falls back).

## 4. Finance

**Model `Transaction`**
- UUID primary key, SoftDeletes.
- Fields: `type` enum (income|expense), `amount` bigint (integer, so minor units / IDR), `description`, `transaction_date` (timestamp, datetime cast), timestamps, `deleted_at`.
- `tags`: belongsToMany via `taggable_relations` (no `related_type` filter on read).

**Where the summary lives**
- Table `metadata`, row `name='finance_summary'`, `data` JSON `{total_income, total_expense, balance}`.
- `RecalculateFinanceSummary::execute()` sums non-trashed transactions with `SUM(CASE type ...)` and calls `Metadata::createOrUpdate`.
- `GetSummary` reads that row as ints, or recalculates when it's missing.
- **Every create, update, delete and restore recalculates synchronously.**
- `RecalculateFinanceSummaryJob` (`tries 3`, `backoff 10`) is used only by `POST /api/finance/recalculate`.

**API** (`auth.orApiKey`, prefix `/api/finance`)
- `GET /transactions` → `{success, data:{transactions:[... with tags], pagination{page, limit, total, totalPages}}}`.
  - Params: `type ∈ {income, expense}`, `search` (description LIKE lower), `tag`, `from` / `to` (`whereDate` on transaction_date, inclusive), `sort_by ∈ {transaction_date, amount, created_at, updated_at}` (default `transaction_date`), `sort_order` passed straight through (default desc), `limit` (default 10).
- `POST /transactions` → 201 `{success, data}`.
  - Validation: `type required|in:income,expense`, `amount required|integer|min:1`, `description nullable|string|max:1000`, `transaction_date nullable|date` (default now), `tag_ids nullable|array`, `tag_ids.* string`.
  - On create, tags are inserted without clearing first.
- `GET /transactions/deleted` → the same wrapper; `onlyTrashed`, ordered `deleted_at desc`, `limit` 10, no filters.
- `GET /transactions/{transaction}` → `{success, data}` with tags.
- `PUT|PATCH /transactions/{transaction}`: all fields nullable. Null or missing keeps the old value. `tag_ids` present → full resync for `related_type='transaction'`.
- `DELETE /transactions/{transaction}` → soft delete → `{success, data:{id, deleted:true}}`.
- `POST /transactions/{transactionId}/restore` → `onlyTrashed()->findOrFail`, so a transaction that isn't trashed → 404.
- `GET /summary` → `{success, data:{total_income, total_expense, balance}}`.
- `POST /recalculate` → queues the job → `{success:true, message:"Recalculate job dispatched. Summary will be updated shortly."}`.

**Web** (`auth`)
- `GET /finance` → `finance/index`.
  - `limit` defaults to 50.
  - Without `all` and without `from`/`to`, it sets `from`/`to` to the current month's first and last day.
  - Props:
    - `transactions`, `pagination`, `summary` (all-time).
    - `period{income, expense, count}`: same filters minus `type`, so switching tabs doesn't change totals.
    - `filters` (only `type, search, tag, from, to, all`).
    - `allTags` (ordered by name).
    - `editing` (`Transaction::with('tags')->find(?edit)`).
- `GET /finance/create` → `/finance?new=1`. `GET /finance/{t}` and `/finance/{t}/edit` → `/finance?edit={id}`.
- POST, PUT and DELETE use the same validation and redirect back with "Transaction added.", "Transaction saved." or "Transaction deleted."
- Tests: `LedgerTest` (period totals, inclusive last day, current-month default, edit modal from query) and `RegressionTest` (finance show → edit modal).

## 5. Files (generic)

**Table `files`**
- Columns: `id` uuid, `original_name`, `filename`, `mime_type`, `size`, `s3_key`, `s3_location`, `s3_bucket`, `s3_region`, `s3_etag`, `related_type` (`note | event | metadata`), `related_id` uuid, `upload_source` (`api | temp-upload`), `metadata` JSON, timestamps, `deleted_at`.
- The model has no SoftDeletes, so `delete()` is a hard delete. `s3_*` fields are `$hidden`.

**API** (`auth.orApiKey`, `Api\FileController`)
- `POST /api/files/upload`
  - Validation: `files required|array|max:10`, `files.* file|max:10240`, `related_type nullable|in:note,event,metadata` (default `note`), `related_id nullable|uuid`, `metadata nullable|array`.
  - S3 key is `{related_type}/Y/m/d/{slug}-{time}.{ext}`.
  - → 201 `{success, data:{files:[{id, original_name, filename, mime_type, size, presigned_url, upload_source, metadata, created_at, updated_at}], count}}`.
  - Error → 500 `{success:false, error:{code:"UPLOAD_ERROR", message}}`.
- `GET /api/files/{file}` → `{success, data:{same fields}}`.
- `DELETE /api/files/{file}` → deletes from S3 and the DB → `{success, data:{id, deleted:true}}`. Error → `DELETE_ERROR` 500.
- `GET /api/notes/{note}/files` → `{success, data:{files:[...], count}}`, ordered `created_at desc`.
- No ownership or type checks on any of these.

**BUG: upload, show and the note file list will fail against real S3**
- `FileController` calls `Storage::disk('s3')->getAdapter()->getClient()`. `getAdapter()` returns the League Flysystem adapter, which has no `getClient()`. That throws a PHP `Error`, which the `catch (\Exception)` blocks don't catch, so the request fails with a 500.
- On upload, the object is already stored in S3 by then, so it's orphaned with no DB row. The note file list only works when the note has zero files.
- Separately, `getCommand('GetObjectCommand')` would throw "Operation not found" (the operation is `GetObject`).
- The working pattern is `Storage::disk('s3')->temporaryUrl(key, +3600s)`, which `Actions/Note/FileHelper` and `Actions/TempUpload/FileHelper` use.

**Presigned URLs**: everywhere they are 3600 s GET URLs on the `s3` disk.

## 6. TempUpload and the public file share

- Metadata `temp-file` row: `data = {expires_at: now+24h (Carbon → ISO string), file_count, files:[{id, original_name, filename, mime_type, size}], uploaded_at}`.
- Metadata `temp-shortlink` row: `data = {shortlink_code, file_ids, expires_at: now+24h, created_at}`.

**`POST /api/temp-upload/upload`** — public, no rate limit
- Validation: `files required|array|max:10`, `files.* file|max:102400` (100 MB).
- `UploadFile` creates the metadata row first. Each file goes to S3 key `temp/Y/m/d/{slug}-{time}-{rand6}.{ext}`, with File `related_type='metadata'`, `related_id=metadata.id`, `upload_source='temp-upload'`. Per-file failures are logged and skipped.
- → 201 `{success, data:{id, name:'temp-file', data:{...}, files:[file rows with presigned_url, s3_* removed]}}`.
- Errors: `INVALID_INPUT` 400, `UPLOAD_FAILED` 500 (message includes the exception text).

**`POST /api/temp-upload/shortlink`** — public
- Validation: `file_ids required|array|min:1|max:50`, `file_ids.* string`.
- Code is `lower(Str::random(8))`, regenerated until unique among `temp-shortlink` rows.
- → 201 `{success, data:{id, shortlink_code, shortlink_url: url('/files/{code}'), file_ids, expires_at}}`.
- Errors: `INVALID_INPUT` 400, `CREATE_FAILED` 500.
- **File ids are not checked at all.** Any File UUID can be shared, including private note attachments.

**`GET /api/temp-upload/shortlink/{code}`** — public
- → `{success, data:{shortlink_code, expires_at, files:[file rows (s3_* hidden) + presigned_url]}}`.
- Missing → 404 `{success:false, error:{code:"NOT_FOUND", message:"Shortlink not found or expired"}}`. Other errors → `FETCH_FAILED` 500.
- **Expiry is not checked at read time.** A link only disappears once cleanup deletes it.
- If `file_ids` is empty, `data` is `[]` plus `expires_at:null`.

**`GET /files/{code}`** — web, no auth (`Web\FileShareController`)
- → Inertia `file-share/index {shortlinkCode, files, expiresAt}`.
- Not found → the same page with `files:[]` and `expiresAt:null`, **HTTP 404** (test: `FileShareTest`).
- Other errors → `abort(500)`.

**`GET /temp-upload`** — `auth` + `IsAdmin`
- → `temp-upload/index`.
- `recentUploads`: last 20 `temp-file` rows as `{id, data, created_at ISO, expires_at}`.
- `recentShortlinks`: last 20 as `{id, shortlink_code, file_ids, shortlink_url, created_at, expires_at}`.

**Cleanup** — hourly, `withoutOverlapping`, schedule name `temp-upload-cleanup` (`app/Actions/TempUpload/CleanupExpired.php`)
- Expired `temp-file` rows: delete each File from S3, then the File row, then the metadata row.
- Expired `temp-shortlink` rows: delete the metadata only.
- Returns `{deleted_files_count, deleted_shortlinks_count, deleted_s3_keys, errors}`, which is logged.
- **Expiry compares strings:** `data->expires_at < now()`, i.e. `"2026-12-05T10:00:00.000000Z"` against `"2026-12-05 10:00:00"`. Because `'T' > ' '`, rows expiring today are only deleted once the **date** has passed, up to about 24 h late.

## 7. ShortLinks

**Tables**
- `short_links`: `id` uuid, `slug` (64, unique), `destination_url`, `title`, `is_active` (default true), `expires_at`, `clicks_count`, `last_clicked_at`, timestamps.
- `short_link_clicks`: `id` uuid, `short_link_id` (FK cascade), `clicked_at`, `referrer_host`, `referrer_url`, `country` char(2), `device_type`, `browser`, `os`, `is_bot`, `visitor_hash`(64), `query_string`, `created_at`. Index on `(short_link_id, clicked_at)`.
- The model appends `short_url = rtrim(config('shortlinks.base_url'),'/').'/'.slug`.
- `isLive()` = `is_active && (expires_at null || future)`.

**Redirect: `GET /s/{slug}`** — edge group, so no session, cookie or CSRF (tested: "the redirect does not start a session")
- `slug` matches `[A-Za-z0-9-]{1,64}`. `ResolveShortLink` looks up `strtolower(slug)` and requires `isLive()`. Otherwise 404.
- On anything other than HEAD, it calls `RecordShortLinkClick` inside a try/catch on `\Throwable`, so recording errors never block the redirect.
- `RecordShortLinkClick`, in one transaction:
  - inserts the click row;
  - when it's **not a bot**, also runs `clicks_count = clicks_count + 1` and sets `last_clicked_at`.
- Response: 302 `redirect()->away(BuildDestinationUrl(destination, raw QUERY_STRING))` with `Cache-Control: no-store, max-age=0`.

**`BuildDestinationUrl`** (`app/Actions/ShortLink/BuildDestinationUrl.php`)
- Empty incoming query → the destination unchanged.
- Otherwise, split off the fragment, split the base and the query, and drop every destination pair whose urldecoded key also appears in the incoming query.
- Result: `base?kept&incoming#fragment`. Raw strings are used, so nothing is re-encoded and `+` stays intact (tested with a Facebook click).

**`VisitorContext::fromRequest`** (`app/Support/ShortLink/VisitorContext.php`)
- `isBot`: UA is empty, or UA matches `/bot|crawl|spider|slurp|facebookexternalhit|whatsapp|telegrambot|discordbot|slackbot|twitterbot|linkedinbot|embedly|headlesschrome|curl|wget|python-requests|go-http-client|okhttp|preview|httpclient|axios|node-fetch/i`.
- `deviceType`: bots → `bot`. Otherwise tablet `/iPad|Tablet|Android(?!.*Mobile)/i` → mobile `/Mobile|iPhone|iPod|Android.*Mobile/i` → desktop `/Windows|Macintosh|X11|Linux|CrOS/i` → `unknown`.
- `browser` (null for bots), checked in order:
  1. `Edg/` / `EdgA/` / `EdgiOS/` → Edge
  2. `OPR/` / `Opera` → Opera
  3. `SamsungBrowser/` → Samsung Internet
  4. `Firefox/` / `FxiOS/` → Firefox
  5. `Chrome/` / `CriOS/` → Chrome
  6. `Safari/` → Safari
  7. otherwise Other
- `os` (null for bots), checked in order:
  1. `iPhone|iPad|iPod` → iOS
  2. `Android` → Android
  3. `CrOS` → ChromeOS
  4. `Windows` → Windows
  5. `Macintosh` / `Mac OS X` → macOS
  6. `Linux` / `X11` → Linux
  7. otherwise Other
- `country`: `CF-IPCountry`, uppercased and trimmed. Must be `^[A-Z]{2}$` and not `XX` or `T1`; otherwise null.
- `referrerHost`: host of `Referer`, lowercased, `www.` stripped. `referrerUrl` is the Referer truncated to 2048.
- `queryString`: raw `QUERY_STRING`, or null.
- `visitorHash`: `substr(sha256(ip.'|'.ua.'|'.APP_KEY), 0, 32)`, where `ip` is `CF-Connecting-IP` or `request->ip()`. The raw IP is never stored.

**Admin API** (`auth.orApiKey` + `IsAdmin`, prefix `/api/links`)
- `GET /` → raw paginator JSON, 20 per page, latest first, `?search=` (slug / title / destination LIKE), `withQueryString`.
- `POST /` → 201 with the raw ShortLink JSON (includes `short_url`).
- `GET /{shortLink}` (by UUID) → raw model JSON.
- `PUT|PATCH /{shortLink}` → refreshed model.
- `PATCH /{shortLink}/toggle` → flips `is_active` → model.
- `DELETE /{shortLink}` → 204 (hard delete; clicks cascade).
- `GET /{shortLink}/stats?range=7d|30d|90d|all&include_bots=bool` → stats (below).

**Validation**
- `StoreShortLinkRequest`: `prepareForValidation` lowercases and trims `slug`, turning `''` into null. Rules:
  - `destination_url required|string|max:2048|url:http,https`
  - `slug nullable|string|regex:/^[a-z0-9-]{1,64}$/|unique:short_links,slug`
  - `title nullable|string|max:255`
  - `expires_at nullable|date|after:now`
  - `is_active sometimes|boolean`
- `UpdateShortLinkRequest` uses `sometimes` on everything:
  - `destination_url sometimes|required|...`
  - `slug sometimes|required|regex|unique ignore(id)`
  - `title sometimes|nullable`
  - `expires_at sometimes|nullable|date` (no `after:now`)
- `CreateShortLink`: when no slug is given, generates 6 characters from `abcdefghijkmnpqrstuvwxyz23456789` (`random_int`), retrying until unique.

**`GetShortLinkStats`** (`app/Actions/ShortLink/GetShortLinkStats.php`)
- Range days come from `{7, 30, 90, all=null}`. An invalid range → `30d`.
- `tz = config('shortlinks.timezone')`, `today` = start of today in `tz`.
- `start` = `today - (days-1)`, or for `all`, the link's `created_at` in `tz` (capped at today).
- Clicks are selected with `clicked_at >= start (UTC)`. Bots are excluded unless `include_bots`.
- Returns `{range, timezone, totals:{clicks, unique_visitors (distinct visitor_hash), bot_clicks}, daily:[{date:'Y-m-d', clicks}] (every day from start to today, zero-filled), referrers, countries, devices, browsers, os}`.
- Each breakdown is `[{label, count}]`, sorted count desc then label asc, top 10. Null labels become `'Direct'` for referrers and `'Unknown'` for the rest.

**Web** (`auth` + `IsAdmin`, prefix `/links`)
- `GET /links` → `links/index {links (all, latest, searched), selected (?link=id, else newest), stats (selected, range), filters{search, range}, shortBase}`.
- POST → redirect `links.index?link=id` with "Short link created."
- PUT → "Short link updated."
- PATCH `toggle` → "Link is live again." or "Link turned off."
- DELETE → "Short link deleted."

**Config** (`config/shortlinks.php`): `base_url = SHORTLINK_BASE_URL` (default `APP_URL/s`; production `https://fariz.dev/s` through a Cloudflare redirect rule), `timezone = SHORTLINK_TIMEZONE` (default `Asia/Jakarta`).

**Tests**: `RedirectTest`, `CreateShortLinkTest`, `ShortLinkApiTest` (admin API key works; non-admin 403; guest 401), `ShortLinkWebTest`, `StatsTest`, and unit `BuildDestinationUrlTest` and `VisitorContextTest`. Mirror these closely.

## 8. Drawings (Excalidraw)

- Table `drawings`: `id` uuid, `user_id` (FK cascade), `title` (default "Untitled Drawing"), `data` longText (array cast), `thumbnail` longText, `is_public` (default false), timestamps.

**JSON API** — `/api/drawings/*`, registered in the web group with `['web','auth']`. So it needs a session cookie plus CSRF (`X-XSRF-TOKEN` from the `XSRF-TOKEN` cookie, see `resources/js/excalidraw/api.ts`). Bearer tokens don't work.
- `GET /` → bare array of the user's drawings `[id, title, thumbnail, is_public, updated_at, created_at]`, ordered `updated_at desc`.
- `POST /`
  - Validation: `title nullable|string|max:255`, `data nullable|array`, `thumbnail nullable|string`.
  - → 201 with the drawing.
- `GET`, `PUT`, `DELETE` and `PATCH /{drawing}/toggle-public` check ownership: not the owner → 403 `{message:"Forbidden"}`.
  - PUT validation adds `is_public nullable|boolean` and returns the drawing.
  - DELETE → `{message:"Deleted"}`.
  - toggle-public → the drawing.

**Web pages** — these are Blade views, **not Inertia**; they mount `resources/js/excalidraw.ts`.
- `GET /excalidraw` → `excalidraw.index` with `drawings`.
- `GET /excalidraw/new` → `excalidraw.editor`.
- `GET /excalidraw/{drawing}` → editor (non-owner → 403).
- `GET /excalidraw/s/{drawing}` → public, no auth. `!is_public` → 404. Otherwise the `excalidraw.share` view with the full drawing JSON embedded in `data-drawing`.
- Test: `ThemeBootstrapTest` (the share page boots the theme before first paint).

## 9. Search (command palette)

- `GET /search` (`auth`, JSON). Validation: `q nullable|string|max:200`, `scope nullable|string`.
- `SearchEverything` (`app/Actions/Search/SearchEverything.php`):
  - scope ∈ `{all, notes, tags, money}`, otherwise `all`.
  - LIKE `%q%` with `% _ \` escaped, so wildcards match literally (tested).
- Response: `{notes:[...], tags:[...], transactions:[...]}`.
  - **notes**: only when `q` is non-empty. Limit 12 when scope is notes, else 6. Matches name / description / link. Name matches rank first, then `updated_at desc`. Item: `{id, name, link, excerpt (strip_tags, collapsed whitespace, max 220 chars), is_public, is_pinned, updated (diffForHumans), tags:[{name, color}]}`. Private notes are included.
  - **tags**: returned even when `q` is empty (most popular). Limit 12 when scope is tags, else 4. Ordered `notes_count desc`. Item: `{id, name, color, notes_count}`.
  - **transactions**: only when `q` is non-empty. Limit 12 when scope is money, else 4. Matches description, ordered `transaction_date desc`. Item: `{id, type, amount, description, date:'Y-m-d'}`.
- Test: `PaletteSearchTest`.

## 10. Dashboard

`GET /dashboard` (`auth`) → `Dashboard` with:
- `finance`: `GetSummary`.
- `notesData{chart, public, favorite, deleted, total}`.
  - `chart` is 7 integers, oldest to today, counted by `DATE(created_at)` with `created_at >= now-7d`.
  - `public` and `favorite` count non-trashed notes; `deleted` counts trashed ones.
- `thisMonth{transactions, income, expense, income_change, expense_change}`.
  - Uses `whereMonth` / `whereYear` on `transaction_date`.
  - `*_change` = `round((this-last)/last*100)`, or null when last month is 0.
- `storage{files: File::count(), bytes: sum(size)}`.
- `recentNotes`: 5 by `updated_at`, fields `[id, name, description, is_pinned, is_public, updated_at]` plus `tags:id,name,color`.
- `recentTransactions`: 5 ordered by `transaction_date desc`, `created_at desc`, fields `[id, type, amount, description, transaction_date]`.
- `apiKeys{active, revoked}` across all users.

## 11. Summarizer and SummarizerService (9router)

- `GET /summarizer` → `summarizer/index` (no props).
- `POST /summarizer/summarize`
  - Validation: `url required|url|max:2048`.
  - Runs synchronously. Failure → back with flash `error`. Success → redirect `summarizer.index` with flash `summary = {success, summary, content_length, url}`.

**`SummarizerService`** (`app/Services/SummarizerService.php`)
- Config:
  - `services.ninerouter.base_url = NINEROUTER_URL` (right `/` trimmed)
  - `api_key = NINEROUTER_KEY` (sent as Bearer)
  - `llm_model = NINEROUTER_LLM_MODEL` (default `glm/glm-5.1`)
  - `fetch_model` hard-coded `fetch-combo`
- Step 1: `filter_var(FILTER_VALIDATE_URL)`; fails → `{success:false, error:'Invalid URL format'}`.
- Step 2, fetch: `POST {base}/v1/web/fetch` with `{model:'fetch-combo', url}`, timeout 300 s. Text is read from `content.text`; missing → `'Failed to fetch content from the URL'`.
- Step 3, LLM: `POST {base}/v1/chat/completions` with `{model, messages:[{role:'system', content:prompt}, {role:'user', content:"--- CONTENT START ---\n\n{content}\n\n--- CONTENT END ---"}], temperature:0.7, max_tokens:8192}`, timeout 300 s.
  - Response parsing: try `json_decode` on the whole body; otherwise regex out the first `{...}`, because 9router appends `data: [DONE]`.
  - Text = `choices[0].message.content`, falling back to `.reasoning_content`.
- Chunking, when the text is longer than 100000 characters:
  - Chunks of 100000 with 1000 overlap.
  - Break point: search the 500 characters before the cut for a sentence end `[.!?]\s+(?=[A-Z]|$)`, then `\n\n`, then `\n`.
  - Each chunk is summarised with a "part i of n" prompt, then a final synthesis prompt runs over the joined chunk summaries. Any chunk failing → the whole call fails (`'Failed to generate summary'`).
- The default system prompt is at `:305-319`: overview plus bullets, no headers.
- `cleanSummary` strips markdown: bold, italic, headers, code, links become `text (url)`, leftover brackets, standalone "Summary / Key Points / …" lines, `* ` bullets become `- `, `---` runs, symbol-only lines, per-line trim, collapsed blank lines.

## 12. Spotify

- Metadata row `name='spotify-token'`, `data={access_token, token_type, expires_in, refresh_token, scope, expires_at}`.
  - `expires_at` is either a Carbon-serialised ISO string with microseconds or `toIso8601String`.
- **`GET /spotify`** (`auth` plus an inline admin check, 403 otherwise)
  - Creates the dummy empty token row if it's missing.
  - → Inertia `Spotify {scopes (array from SPOTIFY_SCOPES csv), spotify:{connected: access_token non-empty, token_type, scope, updated_at}}`.
- **`POST /spotify/generate`** (`auth`, admin)
  - Validation: `scopes array`.
  - Builds `https://accounts.spotify.com/authorize?response_type=code&client_id&scope (space-joined)&state (random hex32)&redirect_uri`.
  - Returns **409 with `X-Inertia-Location`**, an Inertia external redirect.
  - State is **not stored or verified**.
  - Non-admin → back with error.
- **`GET /spotify/callback`** — public
  - `?error` → redirect `/spotify` with flash `error "OAuth error: X"`. No `code` → "Authorization code is required".
  - Otherwise `POST https://accounts.spotify.com/api/token` (form) with `code, redirect_uri, grant_type=authorization_code, client_id, client_secret`. Failure → "Failed to exchange code for token".
  - Saves the token with `expires_at = now + expires_in` via `Metadata::where(...)->update`. If the row doesn't exist, nothing is saved.
  - → flash success "Spotify connected successfully!"
- **`GET /api/spotify/token`** — public, used by fariz.dev
  - Missing `access_token` or `refresh_token` → 404 `{success:false, error:{code:"NO_TOKEN", message:"No Spotify token available. Please connect Spotify first."}}`. Can auto-create the dummy row.
  - If `expires_at - 60s` is in the past: refresh via `POST accounts.spotify.com/api/token` with `{grant_type:refresh_token, refresh_token, client_id, client_secret}`, keeping the old refresh token and setting `expires_at = now+expires_in` (ISO).
  - Refresh failure → 500 `REFRESH_FAILED "Failed to refresh token"`.
  - → `{success:true, data:{access_token, token_type (stored or 'Bearer'), expires_at}}`.
  - Bug: after a refresh, the `expires_at` returned is the **old** value.
  - HTTP timeouts are Laravel defaults (30 s).
- `SpotifyService` (refresh, `formatTrackData` from `GET https://api.spotify.com/v1/me/player`, 204 → null) is used only by the unrouted `stream()`.

## 13. Backup (spatie/laravel-backup)

**Disk selection**
- `BACKUP_DISK`: `s3` → disk `backup_s3`, otherwise `backup_local`.
- `backup_local` root = `BACKUP_ROOT` (default `base_path('backup')`).
- `backup_s3` uses `AWS_BACKUP_*`, each falling back to `AWS_*`. The `path` key (`AWS_BACKUP_PATH`) isn't a Laravel S3 option and is ignored.
- Spatie config: `backup.backup.name = BACKUP_NAME ?? APP_NAME`, database-only, destination is the disk above, optional `BACKUP_ARCHIVE_PASSWORD`.

**Bug: config key mismatch**
- The app's code reads `config('backup.disk', env('BACKUP_DISK','local'))` and `config('backup.name', env('APP_NAME'))`. Neither key exists, so it always falls back to env.
- So listing, downloading and deleting look under the `APP_NAME/` folder even when `BACKUP_NAME` differs from it.
- Once config is cached, `env()` returns null and these fall back to `local` / `laravel-backup`.

**Actions**
- `ListBackups`: lists `*.zip` files under `{appName}/` with `{name, path, size, date 'Y-m-d H:i:s', size_formatted}`, sorted by date desc.
  - On S3, if size or lastModified fail, it falls back to a stream `fstat` or to parsing `YYYY-MM-DD-HH-MM-SS` from the filename.
- `CreateBackup(prefix?)`:
  1. Runs `Artisan backup:run --only-db --disable-notifications`. A non-zero exit → `{success:false, message, output}`.
  2. Takes the newest listed backup.
  3. If a prefix is given, copies it to the prefixed name and deletes the original.
- `DeleteBackup(name)`: appends `.zip` if missing; missing file → `"Backup file not found."`.
- `RestoreBackup(name)`: `Artisan db:restore {backup} --disk={type} --no-interaction`. On failure the message is "Failed to restore database: <last output line>".

**Commands**
- `db:restore {backup?} {--path=} {--disk=} {--skip-runtime-tables}` (`app/Console/Commands/RestoreDatabase.php`)
  - No arguments → lists backups.
  - A numeric argument → index into the list.
  - S3 → downloads to `storage/app/backup-temp-restore/backup.zip`.
  - Unzips and looks for `db-dumps/*.sql`, `*.sql` or `*.sql.gz`.
  - **Always imports into SQLite `database_path('database.sqlite')`** (or the live connection for `:memory:`), whatever `DB_CONNECTION` / `DB_DATABASE` say.
  - MySQL dumps are detected by `ENGINE=` / `AUTO_INCREMENT` / `SET NAMES` / `LOCK TABLES` and converted to SQLite.
  - Import steps: `PRAGMA foreign_keys=OFF` → `SAVEPOINT` → drop the tables the dump recreates → exec the SQL with BEGIN/COMMIT stripped → release; roll back on error.
  - `--skip-runtime-tables` skips `sessions, cache, cache_locks, jobs, job_batches, failed_jobs, events`.
  - Covered by `RestoreDatabaseTest` and `SqliteTransformTest`.
- `db:list` lists backups.
- `app:test-auto-backup` is a debug command.

**`AutoBackupSetting`** — metadata `auto-backup-setting`
- Defaults: `{enabled:true, schedule:'daily', schedule_time:'00:00', max_backups:3}`.
- `update` merges non-null values.
- `getCronExpression()` exists but is used only by the test command.

**Schedule** (`routes/console.php:109-153`)
- Closure named `auto-backup`, `withoutOverlapping`, fixed cron `0 0 * * *` UTC.
- The comment says AppServiceProvider overrides the cron; **it doesn't**. So `schedule` and `schedule_time` are ignored and only `enabled` and `max_backups` are read.
- Steps:
  1. Skip in the `local` environment, or when disabled.
  2. `CreateBackup('auto-')`.
  3. Keep the newest `max_backups` backups whose names start with `auto-`, deleting the rest.
- Manual backups are never pruned. `backup:clean` isn't scheduled.

**Web** (`auth` only, **no admin check**)
- `GET /backups` → `backups/index {disk, settings, server_time:'Y-m-d H:i:s T', auto_backup_disabled_reason (text in local, else null)}`.
- `GET /backups/list` → JSON `{backups:[...]}`, fetched client-side.
- `POST /backups/settings`: takes `enabled, schedule, schedule_time, max_backups` from the request with **no validation** → flash `result "Auto backup settings updated."`.
- `POST /backups` → flash `result "Backup created successfully."` or `error`.
- `GET /backups/{backup}/download`
  - S3: reads the whole object into memory and stream-downloads it.
  - Local: `response()->download`.
  - Missing → redirect with error "Backup file not found."
- `POST /backups/{backup}/restore` and `DELETE /backups/{backup}` → flash `result` or `error`.

## 14. Settings

- `GET /settings` → redirect `/settings/profile`.
- `GET /settings/profile` (`auth`) → `settings/Profile {mustVerifyEmail:false (always), status}`.
- `PATCH /settings/profile` (`auth`)
  - Validation: `name required|string|max:255`, `email required|string|email|max:255|unique:users ignore self`.
  - A changed email sets `email_verified_at=null`. → redirect `profile.edit`.
- `DELETE /settings/profile` (`auth, verified`)
  - Validation: `password required|string|current_password`.
  - Logs out, hard-deletes the user, invalidates the session, regenerates the token → redirect `/`.
- `GET /settings/password` → `settings/Password`.
- `PUT /settings/password` (throttle 6/min)
  - Validation: `current_password required|string|current_password`, `password required|string|Password::default()|confirmed`.
  - → back.
- `GET /settings/appearance` → `settings/Appearance` (no props).
- `GET /settings/two-factor` → `settings/TwoFactor {twoFactorEnabled, requiresConfirmation:true}`.
  - Needs the `password.confirm` middleware. `authorize()` returns false (403) if the 2FA feature is disabled.
  - 2FA enable, confirm, disable, QR, secret and recovery codes are Fortify's `/user/two-factor-*` endpoints.

## 15. Home and miscellaneous

- `GET /` → Inertia `Index` (public).
- **`GET /test`** (web group, public) → `{"message":"Test works!","auth":bool}`. This is leftover debug code.
- `GET /api/health` → `{status:'ok', service:'api', timestamp: ISO8601, version:'1.0.0'}`.
- `GET /up` is Laravel's health route.

## 16. Environment variables that matter

| Area | Variables |
|---|---|
| App | `APP_NAME` (backup folder and session cookie name), `APP_URL` (`url()` for shortlink and file-share URLs, default shortlink base), `APP_KEY` (**part of the shortlink visitor hash**), `APP_ENV` (`local` disables auto-backup; `production` turns on the strict password rule and blocks destructive DB commands), `APP_DEBUG` |
| DB / queue / session | `DB_CONNECTION` (default sqlite), `DB_DATABASE`, `QUEUE_CONNECTION=database` (the pending-status check needs the `jobs` table), `SESSION_DRIVER=database`, `SESSION_LIFETIME`, `SESSION_DOMAIN`, `SESSION_SECURE_COOKIE`, `SESSION_SAME_SITE`, `CACHE_STORE` |
| S3 (files) | `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_DEFAULT_REGION`, `AWS_BUCKET`, `AWS_URL`, `AWS_ENDPOINT`, `AWS_USE_PATH_STYLE_ENDPOINT` |
| S3 (backups) | `AWS_BACKUP_ACCESS_KEY_ID`, `AWS_BACKUP_SECRET_ACCESS_KEY`, `AWS_BACKUP_REGION`, `AWS_BACKUP_BUCKET`, `AWS_BACKUP_URL`, `AWS_BACKUP_ENDPOINT`, `AWS_BACKUP_USE_PATH_STYLE_ENDPOINT`, `AWS_BACKUP_PATH` (ignored), `BACKUP_DISK` (`s3` or local), `BACKUP_NAME`, `BACKUP_ROOT`, `BACKUP_ARCHIVE_PASSWORD` |
| 9router | `NINEROUTER_URL`, `NINEROUTER_KEY`, `NINEROUTER_LLM_MODEL` |
| Spotify | `SPOTIFY_CLIENT_ID`, `SPOTIFY_CLIENT_SECRET`, `SPOTIFY_REDIRECT_URI`, `SPOTIFY_SCOPES` (default `user-read-private,user-read-currently-playing,user-top-read,user-read-playback-state`) |
| Shortlinks | `SHORTLINK_BASE_URL`, `SHORTLINK_TIMEZONE` |
| Other | `SANCTUM_STATEFUL_DOMAINS`, `SANCTUM_TOKEN_PREFIX`, `INERTIA_SSR_*` (SSR on by default), `SCRIBE_AUTH_KEY`, `OCTANE_SERVER` (swoole) |

- The HeadObject calls in `CreateNote`, `UpdateNote` and `UploadFile` build an S3Client **without** `AWS_ENDPOINT`. With a non-AWS endpoint they fail silently, leaving `s3_etag=''` and `s3_location=bucket`.

## 17. Surprises, dead code and bugs

1. `routes/web.php`, `routes/api.php` and `routes/settings.php` are dead. They drift from the live YALR routes (`Home` vs `Index`, an API-key-auth drawings resource that doesn't exist live).
2. `Api\SpotifyController` methods with **no route**: `stream()` (SSE, polls every 1.5 s for up to 210 s; described in `SPOTIFY-SSE-FUTURE.md`), `scopes()`, `generate()` (JSON variant), `refresh()` and `ensureValidToken()` (both refresh without client credentials, so they would fail), and `profile()`. `SpotifyService::getCurrentlyPlaying()` is unused.
3. `/test` is a public debug route.
4. `Api\FileController` upload, show and note file list are broken against real S3 (section 5).
5. `HomeController` is unused (the route is a closure). `App\Models\Role` is unused (`users.role` is an enum string `admin|user`, and only `is_admin` matters). `File::event()` points at a non-existent `App\Models\Event`. The `'event'` related_type is leftover from a removed feature.
6. Auto-backup cron is fixed at midnight UTC; the `schedule` and `schedule_time` settings are ignored. The backup config keys don't match (section 13). `db:restore` always writes to SQLite.
7. API note delete wipes files and tags before the soft delete; web delete doesn't.
8. The temp-upload shortlink accepts any file UUID, private attachments included. Temp shortlink reads don't check expiry. Cleanup's string comparison deletes up to about a day late.
9. `/api/spotify/token` returns the stale `expires_at` after a refresh. The OAuth `state` is never verified. The callback silently does nothing if the metadata row is missing.
10. The `appearance` and `sidebar_state` cookies are read on the server but nothing in the frontend writes them; theming is `localStorage.theme`, dark by default.
11. Backups, dashboard, notes, finance and tags only need any logged-in user. Only `/links`, `/api/links`, `/temp-upload` and `/spotify` require admin. Registration is off, so users come from the seeder or Filament.
12. Sanctum tokens never expire, even though login reports `expires_in: 43200`. `AuthOrApiKey` ignores token `expires_at`; `OptionalAuth` honours it.
13. `SummarizeLinkJob` writes the summary for the URL captured at dispatch, even if the link changed since. The API's `regenerate-summarize` blocks the HTTP request for the whole summarisation.

## 18. Addendum: soul commits after the spec (`0dbc4cb`, `37a6f4a`, 2026-12-04)

The spec was written against `f399394`. Two later commits change behaviour that soul-rust must reproduce:

- **`notes.link_summarize_failures`** (integer, not null, default 0):
  - `SummarizeLinkJob::failed()` runs once every retry is spent. It increments the counter, but only while the note still has the same `link`. It touches the counter column alone, so `updated_at` is not bumped.
  - A successful summary resets the counter to 0. A link change in `UpdateNote` also resets it.
  - `notes:summarize-pending` only dispatches notes with `link_summarize_failures < 3` (`MAX_FAILURES`). A manual trigger or a link change still summarizes.
- **Schedule:** `failed_jobs` rows older than 7 days are pruned daily.
- **`db:restore`** now streams the dump, and `--skip-runtime-tables` works for SQLite dumps. Not ported: soul-rust's restore is the new design in spec §4.15.
- **Seeder:** the admin password comes from `ADMIN_PASSWORD` (random and logged once in production when unset), and demo users are skipped in production. soul-rust's `user:create` command covers user creation instead (spec §4.19).
