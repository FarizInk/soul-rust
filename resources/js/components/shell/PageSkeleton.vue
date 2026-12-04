<template>
    <!-- Stand-in for a page whose data is slow to arrive: a header and a few rows. -->
    <div role="status" aria-busy="true" aria-label="Loading page">
        <div class="fz-skeleton h-10 w-56 rounded-md" />
        <div class="fz-skeleton mt-3 h-4 w-80 max-w-full" />
        <div class="mt-8 flex gap-2">
            <div v-for="i in 3" :key="i" class="fz-skeleton h-9 w-24 rounded-pill" />
        </div>
        <ul class="mt-4 flex flex-col gap-2">
            <li v-for="i in 5" :key="i" class="fz-skeleton h-[76px] rounded-lg" />
        </ul>
    </div>
</template>
