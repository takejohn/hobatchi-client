<script setup lang="ts">
import { ref, computed, onMounted, onBeforeUnmount } from "vue";
import { Channel } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { commands, DownloadEvent, UpdateSummary } from './bindings.js';

const info = ref<UpdateSummary | null>(null);
const downloading = ref(false);
const downloaded = ref(0);
const total = ref<number | null>(null);
const error = ref<string | null>(null);

const progress = computed(() => {
  if (!total.value || total.value <= 0) return 0;

  return Math.min(
    100,
    Math.floor((downloaded.value / total.value) * 100)
  );
});

const onEvent = new Channel<DownloadEvent>();

onMounted(async () => {
  try {
    info.value = await commands.getUpdateInfo();

    onEvent.onmessage = (response) => {
      switch (response.type) {
        case 'progress': {
          if (response.chunkLength == null) {
            throw new TypeError('chunkLength must be a number');
          }
          downloaded.value += response.chunkLength;
          total.value = response.contentLength ?? null;
          break;
        }
        case 'finished': {
          break;
        }
      }
    };
  } catch (e) {
    error.value = String(e);
  }
});

onBeforeUnmount(() => {
  onEvent.onmessage = () => {};
});

async function installUpdate() {
  downloading.value = true;
  error.value = null;

  try {
    await commands.installUpdate(onEvent);
  } catch (e) {
    error.value = String(e);
    downloading.value = false;
  }
}

async function later() {
  await getCurrentWebviewWindow().close();
}
</script>

<template>
  <main class="updater">
    <template v-if="info">
      <h2>新しいバージョンがあります！</h2>

      <div class="version">
        <strong>{{ info.version }}</strong>
      </div>

      <p>
        現在のバージョン：{{ info.currentVersion }}
      </p>

      <section v-if="info.body">
        <h3>更新内容</h3>
        <p class="notes">{{ info.body }}</p>
      </section>

      <section v-if="downloading">
        <p>アップデートをダウンロードしています...</p>

        <progress :value="progress" max="100" />

        <p>{{ progress }}%</p>
      </section>

      <p v-if="error" class="error">
        {{ error }}
      </p>

      <div class="buttons">
        <button
          :disabled="downloading"
          @click="installUpdate"
        >
          {{ downloading ? "アップデート中..." : "アップデートする" }}
        </button>

        <button
          v-if="!downloading"
          class="secondary"
          @click="later"
        >
          あとで
        </button>
      </div>
    </template>

    <p v-else-if="error" class="error">
      {{ error }}
    </p>

    <p v-else>
      更新情報を読み込んでいます...
    </p>
  </main>
</template>

<style scoped>
.updater {
  padding: 28px;
  font-family: sans-serif;
  color: #333;
}

.version {
  font-size: 32px;
  font-weight: bold;
}

.notes {
  white-space: pre-wrap;
  line-height: 1.6;
}

.buttons {
  display: flex;
  gap: 12px;
  margin-top: 24px;
}

button {
  padding: 12px 20px;
  border: none;
  border-radius: 8px;
  background: #2563eb;
  color: white;
  cursor: pointer;
}

button:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.secondary {
  background: #777;
}

progress {
  width: 100%;
}

.error {
  color: #dc2626;
}
</style>
