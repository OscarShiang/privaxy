<script setup>
import { ref, onMounted } from 'vue';

const customFilters = ref('');
const exclusions = ref('');
const filterLists = ref([]);
const message = ref('');

const fetchConfig = async () => {
  try {
    const filtersRes = await fetch('/api/custom_filters');
    const filtersData = await filtersRes.json();
    customFilters.value = filtersData.filters;

    const exclRes = await fetch('/api/exclusions');
    const exclData = await exclRes.json();
    exclusions.value = exclData.exclusions;

    const listRes = await fetch('/api/filters');
    const listData = await listRes.json();
    filterLists.value = listData.filters;
  } catch (err) {
    console.error('Failed to fetch config:', err);
    showMessage('Failed to load configuration', 'error');
  }
};

const saveCustomFilters = async () => {
  try {
    await fetch('/api/custom_filters', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ filters: customFilters.value })
    });
    showMessage('Custom filters saved successfully');
  } catch (err) {
    showMessage('Failed to save custom filters', 'error');
  }
};

const saveExclusions = async () => {
  try {
    await fetch('/api/exclusions', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ exclusions: exclusions.value })
    });
    showMessage('Exclusions saved successfully');
  } catch (err) {
    showMessage('Failed to save exclusions', 'error');
  }
};

const toggleFilterList = async (filename, enabled) => {
  try {
    const res = await fetch('/api/filter_status', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify([{ file_name: filename, enabled }])
    });
    const updatedLists = await res.json();
    filterLists.value = updatedLists;
    showMessage(`Filter list ${enabled ? 'enabled' : 'disabled'}`);
  } catch (err) {
    showMessage('Failed to update filter list status', 'error');
  }
};

const showMessage = (msg, type = 'success') => {
  message.value = { text: msg, type };
  setTimeout(() => { message.value = ''; }, 3000);
};

onMounted(fetchConfig);
</script>

<template>
  <div class="space-y-6">
    <div v-if="message" :class="message.type === 'error' ? 'bg-red-100 text-red-700' : 'bg-green-100 text-green-700'" class="p-4 rounded shadow">
      {{ message.text }}
    </div>

    <div class="bg-white shadow rounded-lg p-6">
      <h2 class="text-xl font-semibold text-gray-800 mb-4">Filter Lists</h2>
      <div class="space-y-3">
        <div v-for="list in filterLists" :key="list.file_name" class="flex items-center justify-between p-3 bg-gray-50 border border-gray-200 rounded">
          <div>
            <div class="font-medium text-gray-800">{{ list.name }}</div>
            <div class="text-sm text-gray-500">{{ list.file_name }}</div>
          </div>
          <label class="flex items-center cursor-pointer">
            <div class="relative">
              <input type="checkbox" class="sr-only" :checked="list.is_enabled" @change="toggleFilterList(list.file_name, $event.target.checked)">
              <div :class="list.is_enabled ? 'bg-blue-500' : 'bg-gray-300'" class="block w-10 h-6 rounded-full transition-colors"></div>
              <div :class="list.is_enabled ? 'translate-x-full border-blue-500' : 'translate-x-0 border-gray-300'" class="absolute left-1 top-1 bg-white w-4 h-4 rounded-full transition-transform transform"></div>
            </div>
          </label>
        </div>
      </div>
    </div>

    <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
      <div class="bg-white shadow rounded-lg p-6">
        <h2 class="text-xl font-semibold text-gray-800 mb-4">Custom Filters</h2>
        <textarea
          v-model="customFilters"
          rows="10"
          class="w-full p-3 border border-gray-300 rounded font-mono text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 mb-4"
          placeholder="Add custom Adblock rules here..."
        ></textarea>
        <button @click="saveCustomFilters" class="w-full bg-blue-600 hover:bg-blue-700 text-white font-medium py-2 px-4 rounded transition-colors">
          Save Custom Filters
        </button>
      </div>

      <div class="bg-white shadow rounded-lg p-6">
        <h2 class="text-xl font-semibold text-gray-800 mb-4">Exclusions</h2>
        <textarea
          v-model="exclusions"
          rows="10"
          class="w-full p-3 border border-gray-300 rounded font-mono text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 mb-4"
          placeholder="Add domains to exclude from proxying (one per line)..."
        ></textarea>
        <button @click="saveExclusions" class="w-full bg-blue-600 hover:bg-blue-700 text-white font-medium py-2 px-4 rounded transition-colors">
          Save Exclusions
        </button>
      </div>
    </div>
  </div>
</template>