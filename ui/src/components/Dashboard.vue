<script setup>
import { ref, onMounted } from 'vue';

const stats = ref({
  proxied_requests: 0,
  blocked_requests: 0,
  modified_responses: 0
});
const blockingEnabled = ref(true);

const toggleBlocking = async () => {
  const newState = !blockingEnabled.value;
  try {
    await fetch('/api/blocking', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ enabled: newState })
    });
    blockingEnabled.value = newState;
  } catch (err) {
    console.error('Failed to toggle blocking:', err);
  }
};

const requests = ref([]);

onMounted(async () => {
  try {
    const res = await fetch('/api/blocking');
    const data = await res.json();
    blockingEnabled.value = data.enabled;
  } catch (err) {
    console.error('Failed to fetch blocking state:', err);
  }

  const sse = new EventSource('/api/statistics');
  sse.onmessage = (event) => {
    try {
      const data = JSON.parse(event.data);
      if (data.type === 'statistics') {
        stats.value = data.payload;
      } else if (data.type === 'request') {
        requests.value.unshift(data.payload);
        if (requests.value.length > 50) {
          requests.value.pop();
        }
      }
    } catch (err) {
      console.error('Error parsing SSE data:', err);
    }
  };
});
</script>

<template>
  <div class="bg-white shadow rounded-lg p-6 mb-6">
    <div class="flex justify-between items-center mb-4">
      <h2 class="text-xl font-semibold text-gray-800">Dashboard</h2>
      <button
        @click="toggleBlocking"
        :class="blockingEnabled ? 'bg-green-500 hover:bg-green-600' : 'bg-red-500 hover:bg-red-600'"
        class="text-white px-4 py-2 rounded transition-colors"
      >
        {{ blockingEnabled ? 'Blocking Enabled' : 'Blocking Disabled' }}
      </button>
    </div>

    <div class="grid grid-cols-1 md:grid-cols-3 gap-4 mb-6">
      <div class="bg-gray-50 p-4 rounded border border-gray-200">
        <div class="text-sm text-gray-500 uppercase tracking-wide">Proxied Requests</div>
        <div class="text-3xl font-bold text-gray-800">{{ stats.proxied_requests.toLocaleString() }}</div>
      </div>
      <div class="bg-gray-50 p-4 rounded border border-gray-200">
        <div class="text-sm text-gray-500 uppercase tracking-wide">Blocked Requests</div>
        <div class="text-3xl font-bold text-red-600">{{ stats.blocked_requests.toLocaleString() }}</div>
      </div>
      <div class="bg-gray-50 p-4 rounded border border-gray-200">
        <div class="text-sm text-gray-500 uppercase tracking-wide">Modified Responses</div>
        <div class="text-3xl font-bold text-blue-600">{{ stats.modified_responses.toLocaleString() }}</div>
      </div>
    </div>

    <h3 class="text-lg font-medium text-gray-800 mb-2">Recent Requests</h3>
    <div class="overflow-x-auto bg-gray-50 border border-gray-200 rounded">
      <table class="min-w-full divide-y divide-gray-200">
        <thead class="bg-gray-100">
          <tr>
            <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">Time</th>
            <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">Method</th>
            <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">URL</th>
            <th class="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">Status</th>
          </tr>
        </thead>
        <tbody class="bg-white divide-y divide-gray-200">
          <tr v-for="(req, index) in requests" :key="index" :class="{'bg-red-50': req.blocked, 'bg-blue-50': req.modified}">
            <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-500">
              {{ new Date().toLocaleTimeString() }} <!-- Temporary until event has time -->
            </td>
            <td class="px-6 py-4 whitespace-nowrap text-sm text-gray-900 font-medium">{{ req.method }}</td>
            <td class="px-6 py-4 text-sm text-gray-500 break-all">{{ req.url }}</td>
            <td class="px-6 py-4 whitespace-nowrap text-sm">
              <span v-if="req.blocked" class="px-2 inline-flex text-xs leading-5 font-semibold rounded-full bg-red-100 text-red-800">Blocked</span>
              <span v-else-if="req.modified" class="px-2 inline-flex text-xs leading-5 font-semibold rounded-full bg-blue-100 text-blue-800">Modified</span>
              <span v-else class="px-2 inline-flex text-xs leading-5 font-semibold rounded-full bg-green-100 text-green-800">Allowed</span>
            </td>
          </tr>
          <tr v-if="requests.length === 0">
            <td colspan="4" class="px-6 py-4 text-center text-sm text-gray-500">No requests captured yet.</td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>