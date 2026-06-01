<script setup>
import { ref } from 'vue';
import Dashboard from './components/Dashboard.vue';
import Settings from './components/Settings.vue';

const currentTab = ref('dashboard');
</script>

<template>
  <div class="min-h-screen bg-gray-100 font-sans text-gray-900">
    <nav class="bg-white shadow-sm">
      <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
        <div class="flex justify-between h-16">
          <div class="flex items-center">
            <span class="text-2xl font-bold text-blue-600">Privaxy</span>
          </div>
          <div class="flex items-center space-x-4">
            <button
              @click="currentTab = 'dashboard'"
              :class="currentTab === 'dashboard' ? 'text-blue-600 border-b-2 border-blue-600' : 'text-gray-500 hover:text-gray-700'"
              class="px-3 py-2 text-sm font-medium transition-colors"
            >
              Dashboard
            </button>
            <button
              @click="currentTab = 'settings'"
              :class="currentTab === 'settings' ? 'text-blue-600 border-b-2 border-blue-600' : 'text-gray-500 hover:text-gray-700'"
              class="px-3 py-2 text-sm font-medium transition-colors"
            >
              Settings
            </button>
          </div>
        </div>
      </div>
    </nav>

    <main class="max-w-7xl mx-auto py-6 sm:px-6 lg:px-8">
      <Dashboard v-if="currentTab === 'dashboard'" />
      <Settings v-if="currentTab === 'settings'" />
    </main>
  </div>
</template>