<script setup lang="ts">
import { Head, router } from '@inertiajs/vue3';
import { AlertTriangle, Database, Download, RefreshCw, RotateCcw, Sparkles, Trash2 } from '@lucide/vue';
import axios from 'axios';
import { computed, onMounted, ref } from 'vue';
import Button from '@/components/ds/Button.vue';
import EmptyState from '@/components/ds/EmptyState.vue';
import FilterTabs from '@/components/ds/FilterTabs.vue';
import PageHeader from '@/components/ds/PageHeader.vue';
import { Switch } from '@/components/ui/switch';
import { useConfirm } from '@/composables/useConfirm';
import FluidAppLayout from '@/layouts/FluidAppLayout.vue';
import backupsRoute from '@/routes/backups';

interface Backup {
    name: string;
    path: string;
    /** null when the disk couldn't report it. */
    size: number | null;
    date: string;
    size_formatted: string;
    /** spatie's `.zip` archives from soul: downloadable, never restorable. */
    legacy: boolean;
}

interface AutoBackupSettings {
    enabled: boolean;
    schedule: string;
    schedule_time: string;
    max_backups: number;
}

interface Props {
    disk: string;
    settings: AutoBackupSettings;
    server_time: string;
    auto_backup_disabled_reason: string | null;
}

const props = defineProps<Props>();

// Loading states
const creating = ref(false);
const restoring = ref<string | null>(null);
const deleting = ref<string | null>(null);
const savingSettings = ref(false);
const settingsErrors = ref<Record<string, string>>({});

// Backup list — loaded client-side via axios so the page renders immediately
// without waiting on the (potentially slow) external disk read.
const backups = ref<Backup[]>([]);
const loadingBackups = ref(true);
const backupsError = ref<string | null>(null);

const fetchBackups = async () => {
    loadingBackups.value = true;
    backupsError.value = null;
    try {
        const { data } = await axios.get<{ backups: Backup[] }>(backupsRoute.list().url);
        backups.value = data.backups;
    } catch {
        backups.value = [];
        backupsError.value = 'Failed to load backups. Please try again.';
    } finally {
        loadingBackups.value = false;
    }
};

onMounted(fetchBackups);

// Server time
const serverTime = ref(props.server_time);

// Settings form
const settingsForm = ref({
    enabled: props.settings.enabled,
    schedule: props.settings.schedule,
    schedule_time: props.settings.schedule_time,
    max_backups: props.settings.max_backups,
});

const isAutoBackup = (backupName: string) => {
    return backupName.startsWith('auto-');
};

const downloadBackup = (backupName: string) => {
    window.location.href = backupsRoute.download(backupName).url;
};

const createBackup = () => {
    creating.value = true;
    router.post(
        backupsRoute.store().url,
        {},
        {
            onFinish: () => {
                creating.value = false;
                fetchBackups();
            },
        },
    );
};

const restoreBackup = async (backupName: string) => {
    const ok = await confirm({
        title: 'Restore this backup?',
        body: `The current database is replaced with ${backupName}. Anything saved after it was taken is lost.`,
        confirmLabel: 'Restore backup',
        tone: 'danger',
    });
    if (!ok) return;
    restoring.value = backupName;
    router.post(
        backupsRoute.restore(backupName).url,
        {},
        {
            onFinish: () => {
                restoring.value = null;
                fetchBackups();
            },
        },
    );
};

const deleteBackup = async (backupName: string) => {
    const ok = await confirm({
        title: 'Delete this backup?',
        body: `${backupName} is removed from ${props.disk}. This cannot be undone.`,
        confirmLabel: 'Delete backup',
        tone: 'danger',
    });
    if (!ok) return;
    deleting.value = backupName;
    router.delete(backupsRoute.destroy(backupName).url, {
        onFinish: () => {
            deleting.value = null;
            fetchBackups();
        },
    });
};

const saveSettings = () => {
    savingSettings.value = true;
    router.post(backupsRoute.settings().url, settingsForm.value, {
        onSuccess: () => {
            settingsErrors.value = {};
        },
        onError: (errors) => {
            settingsErrors.value = errors;
        },
        onFinish: () => {
            savingSettings.value = false;
        },
    });
};

const confirm = useConfirm();
const tab = ref<'snapshots' | 'schedule'>('snapshots');
const totalSize = computed(() => {
    const b = backups.value.reduce((n, x) => n + (x.size ?? 0), 0);
    return b < 1048576
        ? `${(b / 1024).toFixed(0)} KB`
        : b < 1073741824
          ? `${(b / 1048576).toFixed(1)} MB`
          : `${(b / 1073741824).toFixed(2)} GB`;
});
const latest = computed(() => backups.value[0] ?? null);
const formatDate = (d: string) => {
    const date = new Date(d.includes('T') ? d : d.replace(' ', 'T'));
    return isNaN(date.getTime())
        ? d
        : date.toLocaleString('en-GB', {
              day: 'numeric',
              month: 'short',
              year: 'numeric',
              hour: '2-digit',
              minute: '2-digit',
          });
};
const relative = (d: string) => {
    const t = new Date(d.includes('T') ? d : d.replace(' ', 'T')).getTime();
    if (isNaN(t)) return '';
    const h = Math.round((Date.now() - t) / 3600000);
    return h < 1 ? 'less than an hour ago' : h < 48 ? `${h} hours ago` : `${Math.round(h / 24)} days ago`;
};
const schedules = [
    { value: 'daily', label: 'Daily' },
    { value: 'weekly', label: 'Weekly' },
    { value: 'monthly', label: 'Monthly' },
];
</script>

<template>
    <Head title="Backups" />

    <FluidAppLayout>
        <PageHeader title="Backups" :subtitle="`Database snapshots stored on ${disk}. Server time ${serverTime}.`">
            <template #actions>
                <Button variant="primary" :icon="RefreshCw" :loading="creating" @click="createBackup"
                    >Back up now</Button
                >
            </template>
        </PageHeader>

        <div
            v-if="auto_backup_disabled_reason"
            class="bg-card mt-6 flex items-center gap-4 rounded-lg p-4"
            role="status"
        >
            <span
                class="bg-tile-lime text-ink-on-bright inline-flex size-10 shrink-0 items-center justify-center rounded-md"
                aria-hidden="true"
                ><AlertTriangle :size="18"
            /></span>
            <div>
                <p class="text-sm font-medium">Automatic backups are off</p>
                <p class="text-ink-muted mt-0.5 text-[13px]">{{ auto_backup_disabled_reason }}</p>
            </div>
        </div>

        <!-- Status -->
        <section class="mt-8 grid gap-3 sm:grid-cols-3" aria-label="Backup status">
            <div class="bg-tile-void text-ink-on-dark rounded-lg p-6">
                <p class="text-ink-on-dark-muted text-[13px]">Latest backup</p>
                <p class="mt-3 text-title">{{ latest ? relative(latest.date) : loadingBackups ? '…' : 'None yet' }}</p>
                <p v-if="latest" class="text-ink-on-dark-muted mt-1 font-mono text-[12px]">
                    {{ formatDate(latest.date) }}
                </p>
            </div>
            <div class="bg-card rounded-lg p-6">
                <p class="text-ink-muted text-[13px]">Kept</p>
                <p class="mt-3 font-mono text-[28px] leading-none tabular-nums">{{ backups.length }}</p>
                <p class="text-ink-muted mt-2 text-[12px]">snapshots · {{ totalSize }}</p>
            </div>
            <button
                type="button"
                class="bg-card hover:bg-control rounded-lg p-6 text-left transition-colors"
                @click="tab = 'schedule'"
            >
                <p class="text-ink-muted text-[13px]">Schedule</p>
                <p class="mt-3 text-title first-letter:uppercase">
                    {{ settings.enabled ? `${settings.schedule} at ${settings.schedule_time}` : 'Manual only' }}
                </p>
                <p class="text-ink-muted mt-1 text-[12px]">keeps the last {{ settings.max_backups }}</p>
            </button>
        </section>

        <FilterTabs
            v-model="tab"
            label="Backups view"
            :options="[
                { value: 'snapshots', label: 'Snapshots', count: backups.length },
                { value: 'schedule', label: 'Schedule' },
            ]"
            class="mt-8"
        />

        <!-- Snapshots -->
        <section v-if="tab === 'snapshots'" class="mt-4" aria-label="Snapshots">
            <ul v-if="loadingBackups" class="flex flex-col gap-2" aria-busy="true">
                <li v-for="i in 3" :key="i" class="bg-card fz-skeleton h-[76px] rounded-lg" />
            </ul>
            <EmptyState
                v-else-if="backupsError"
                :icon="AlertTriangle"
                title="Couldn't load backups"
                :body="backupsError"
            >
                <Button size="sm" @click="fetchBackups">Try again</Button>
            </EmptyState>
            <EmptyState
                v-else-if="!backups.length"
                :icon="Database"
                title="No backups yet"
                body="Back up now to keep a copy of the database you can restore later."
            >
                <Button variant="primary" size="sm" :icon="RefreshCw" :loading="creating" @click="createBackup"
                    >Back up now</Button
                >
            </EmptyState>
            <ul v-else class="flex flex-col gap-2">
                <li
                    v-for="b in backups"
                    :key="b.path"
                    class="bg-card flex flex-wrap items-center gap-x-4 gap-y-3 rounded-lg p-3 sm:p-4"
                >
                    <span
                        class="inline-flex size-11 shrink-0 items-center justify-center rounded-md"
                        :class="
                            isAutoBackup(b.name) ? 'bg-tile-violet text-ink-on-dark' : 'bg-tile-deep text-ink-on-dark'
                        "
                        :title="isAutoBackup(b.name) ? 'Automatic' : 'Manual'"
                    >
                        <Sparkles v-if="isAutoBackup(b.name)" :size="18" aria-label="Automatic" />
                        <Database v-else :size="18" aria-label="Manual" />
                    </span>
                    <span class="min-w-0 flex-1">
                        <span class="block truncate font-mono text-[13px]">{{ b.name }}</span>
                        <span class="text-ink-muted mt-0.5 block text-[12px]"
                            >{{ formatDate(b.date) }} · {{ b.size_formatted }} ·
                            {{ b.legacy ? 'old format' : isAutoBackup(b.name) ? 'automatic' : 'manual' }}</span
                        >
                    </span>
                    <span class="flex shrink-0 items-center gap-1">
                        <Button size="sm" variant="ghost" :icon="Download" @click="downloadBackup(b.name)"
                            >Download</Button
                        >
                        <Button
                            v-if="!b.legacy"
                            size="sm"
                            variant="ghost"
                            :icon="RotateCcw"
                            :loading="restoring === b.name"
                            @click="restoreBackup(b.name)"
                            >Restore</Button
                        >
                        <button
                            type="button"
                            class="text-ink-muted hover:text-negative hover:bg-control inline-flex size-9 items-center justify-center rounded-pill disabled:opacity-40"
                            :aria-label="`Delete ${b.name}`"
                            :disabled="deleting === b.name"
                            @click="deleteBackup(b.name)"
                        >
                            <Trash2 :size="16" />
                        </button>
                    </span>
                </li>
            </ul>
        </section>

        <!-- Schedule -->
        <form v-else class="bg-card mt-4 flex flex-col gap-6 rounded-lg p-6 sm:p-8" @submit.prevent="saveSettings">
            <label class="flex items-center justify-between gap-4">
                <span>
                    <span class="text-title block">Automatic backups</span>
                    <span class="text-ink-muted text-sm"
                        >Soul backs up the database on a schedule (server time zone) and prunes old automatic
                        copies.</span
                    >
                </span>
                <Switch v-model="settingsForm.enabled" aria-label="Automatic backups" />
            </label>

            <fieldset
                class="fz-field"
                :disabled="!settingsForm.enabled"
                :class="{ 'opacity-50': !settingsForm.enabled }"
            >
                <legend class="fz-field-label mb-2">How often</legend>
                <div class="fz-seg grid max-w-sm grid-cols-3" role="radiogroup" aria-label="How often">
                    <button
                        v-for="s in schedules"
                        :key="s.value"
                        type="button"
                        role="radio"
                        :aria-checked="settingsForm.schedule === s.value"
                        class="rounded-pill py-2 text-[13px] font-medium"
                        :class="settingsForm.schedule === s.value ? 'bg-ink text-card' : 'text-ink-muted'"
                        @click="settingsForm.schedule = s.value"
                    >
                        {{ s.label }}
                    </button>
                </div>
            </fieldset>

            <div class="grid max-w-sm grid-cols-2 gap-4" :class="{ 'opacity-50': !settingsForm.enabled }">
                <div class="fz-field">
                    <label for="schedule-time" class="fz-field-label">At</label>
                    <div class="fz-control">
                        <input
                            id="schedule-time"
                            v-model="settingsForm.schedule_time"
                            type="time"
                            :disabled="!settingsForm.enabled"
                            class="w-full bg-transparent font-mono text-[14px] outline-none"
                        />
                    </div>
                    <p v-if="settingsErrors.schedule_time" class="fz-field-error">{{ settingsErrors.schedule_time }}</p>
                </div>
                <div class="fz-field">
                    <label for="max-backups" class="fz-field-label">Keep the last</label>
                    <div class="fz-control">
                        <input
                            id="max-backups"
                            v-model.number="settingsForm.max_backups"
                            type="number"
                            min="1"
                            max="100"
                            :disabled="!settingsForm.enabled"
                            class="w-full bg-transparent font-mono text-[14px] outline-none"
                        />
                    </div>
                    <p v-if="settingsErrors.max_backups" class="fz-field-error">{{ settingsErrors.max_backups }}</p>
                </div>
            </div>
            <p v-if="settingsErrors.enabled || settingsErrors.schedule" class="fz-field-error">
                {{ settingsErrors.enabled ?? settingsErrors.schedule }}
            </p>

            <div class="flex justify-end">
                <Button type="submit" variant="primary" :loading="savingSettings">Save schedule</Button>
            </div>
        </form>
    </FluidAppLayout>
</template>
