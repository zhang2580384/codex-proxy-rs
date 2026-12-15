<script setup lang="ts">
import type { AccountCandyCheckSettings } from '@/api'
import { ZButton, ZCheckbox, ZDialog, ZForm, ZFormItem, ZInput, ZSelect } from '@codex-proxy/ui'
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { getAccountCandyCheckSettings, updateAccountCandyCheckSettings } from '@/api'
import { useAsyncAction } from '@/composables/useAsyncAction'

const emit = defineEmits<{ saved: [] }>()
const open = defineModel<boolean>({ required: true })

interface CandySettingsForm {
  model: string
  reasoningEffort: string
  intervalMinutes: string
  requestTimeoutSeconds: string
  defaultEnabled: boolean
  pauseOnWrongAnswer: boolean
  wrongAnswerThreshold: string
  wrongAnswerRetrySeconds: string
  pauseOnRequestError: boolean
  requestErrorThreshold: string
  requestErrorRetrySeconds: string
  resumeOnPass: boolean
  stopOnUnauthorized: boolean
  pauseOnConsecutive429: boolean
  pauseOnRateLimit: boolean
  rateLimitCooldownMinutes: string
  maxConcurrency: string
}

const { t } = useI18n({ useScope: 'global' })
const form = ref<CandySettingsForm>()
const { loading, run } = useAsyncAction()

const reasoningOptions = computed(() => ['minimal', 'low', 'medium', 'high'].map(value => ({ value, label: value })))

function toForm(settings: AccountCandyCheckSettings): CandySettingsForm {
  return {
    model: settings.model,
    reasoningEffort: settings.reasoningEffort,
    intervalMinutes: String(settings.intervalMinutes),
    requestTimeoutSeconds: String(settings.requestTimeoutSeconds),
    defaultEnabled: settings.defaultEnabled,
    pauseOnWrongAnswer: settings.pauseOnWrongAnswer,
    wrongAnswerThreshold: String(settings.wrongAnswerThreshold),
    wrongAnswerRetrySeconds: String(settings.wrongAnswerRetrySeconds),
    pauseOnRequestError: settings.pauseOnRequestError,
    requestErrorThreshold: String(settings.requestErrorThreshold),
    requestErrorRetrySeconds: String(settings.requestErrorRetrySeconds),
    resumeOnPass: settings.resumeOnPass,
    stopOnUnauthorized: settings.stopOnUnauthorized,
    pauseOnConsecutive429: settings.pauseOnConsecutive429,
    pauseOnRateLimit: settings.pauseOnRateLimit,
    rateLimitCooldownMinutes: String(settings.rateLimitCooldownMinutes),
    maxConcurrency: String(settings.maxConcurrency),
  }
}

function fromForm(value: CandySettingsForm): AccountCandyCheckSettings {
  return {
    model: value.model.trim(),
    reasoningEffort: value.reasoningEffort,
    intervalMinutes: Number(value.intervalMinutes),
    requestTimeoutSeconds: Number(value.requestTimeoutSeconds),
    defaultEnabled: value.defaultEnabled,
    pauseOnWrongAnswer: value.pauseOnWrongAnswer,
    wrongAnswerThreshold: Number(value.wrongAnswerThreshold),
    wrongAnswerRetrySeconds: Number(value.wrongAnswerRetrySeconds),
    pauseOnRequestError: value.pauseOnRequestError,
    requestErrorThreshold: Number(value.requestErrorThreshold),
    requestErrorRetrySeconds: Number(value.requestErrorRetrySeconds),
    resumeOnPass: value.resumeOnPass,
    stopOnUnauthorized: value.stopOnUnauthorized,
    pauseOnConsecutive429: value.pauseOnConsecutive429,
    pauseOnRateLimit: value.pauseOnRateLimit,
    rateLimitCooldownMinutes: Number(value.rateLimitCooldownMinutes),
    maxConcurrency: Number(value.maxConcurrency),
  }
}

async function load() {
  await run(async () => {
    const { settings } = await getAccountCandyCheckSettings()
    form.value = toForm(settings)
  })
}

async function save() {
  if (!form.value || loading.value)
    return
  await run(async () => {
    const { settings } = await updateAccountCandyCheckSettings(fromForm(form.value!))
    form.value = toForm(settings)
    emit('saved')
    open.value = false
  })
}

watch(open, (value) => {
  if (value)
    void load()
})
</script>

<template>
  <ZDialog
    v-model="open"
    :title="t('accounts.candyCheck.settings.title')"
    :description="t('accounts.candyCheck.rule')"
    width="40rem"
    :close-on-click-modal="!loading"
    :close-on-press-escape="!loading"
    :show-close="!loading"
  >
    <ZForm v-if="form" :model="form" :show-message="false" class="gap-4">
      <div class="grid gap-3 sm:grid-cols-2">
        <ZFormItem :label="t('accounts.candyCheck.settings.model')">
          <ZInput v-model="form.model" :disabled="loading" />
        </ZFormItem>
        <ZFormItem :label="t('accounts.candyCheck.settings.reasoningEffort')">
          <ZSelect v-model="form.reasoningEffort" class="w-full" :options="reasoningOptions" :disabled="loading" />
        </ZFormItem>
        <ZFormItem :label="t('accounts.candyCheck.settings.intervalMinutes')">
          <ZInput v-model="form.intervalMinutes" type="number" min="1" max="1080" step="1" :disabled="loading">
            <template #suffix>{{ t('accounts.candyCheck.settings.minutes') }}</template>
          </ZInput>
        </ZFormItem>
        <ZFormItem :label="t('accounts.candyCheck.settings.requestTimeoutSeconds')">
          <ZInput v-model="form.requestTimeoutSeconds" type="number" min="5" max="600" step="1" :disabled="loading">
            <template #suffix>{{ t('accounts.candyCheck.settings.seconds') }}</template>
          </ZInput>
        </ZFormItem>
      </div>
      <ZCheckbox v-model="form.defaultEnabled" :label="t('accounts.candyCheck.settings.defaultEnabled')" :disabled="loading" />
      <section class="grid gap-3 rounded-z bg-z-fill-quaternary p-3">
        <ZCheckbox v-model="form.pauseOnWrongAnswer" :label="t('accounts.candyCheck.settings.pauseOnWrongAnswer')" :disabled="loading" />
        <div class="grid gap-3 sm:grid-cols-2">
          <ZFormItem :label="t('accounts.candyCheck.settings.wrongAnswerThreshold')">
            <ZInput v-model="form.wrongAnswerThreshold" type="number" min="1" max="10" step="1" :disabled="loading" />
          </ZFormItem>
          <ZFormItem :label="t('accounts.candyCheck.settings.wrongAnswerRetrySeconds')">
            <ZInput v-model="form.wrongAnswerRetrySeconds" type="number" min="0" max="3600" step="1" :disabled="loading">
              <template #suffix>{{ t('accounts.candyCheck.settings.seconds') }}</template>
            </ZInput>
          </ZFormItem>
        </div>
      </section>
      <section class="grid gap-3 rounded-z bg-z-fill-quaternary p-3">
        <ZCheckbox v-model="form.pauseOnRequestError" :label="t('accounts.candyCheck.settings.pauseOnRequestError')" :disabled="loading" />
        <div class="grid gap-3 sm:grid-cols-2">
          <ZFormItem :label="t('accounts.candyCheck.settings.requestErrorThreshold')">
            <ZInput v-model="form.requestErrorThreshold" type="number" min="1" max="10" step="1" :disabled="loading" />
          </ZFormItem>
          <ZFormItem :label="t('accounts.candyCheck.settings.requestErrorRetrySeconds')">
            <ZInput v-model="form.requestErrorRetrySeconds" type="number" min="0" max="3600" step="1" :disabled="loading">
              <template #suffix>{{ t('accounts.candyCheck.settings.seconds') }}</template>
            </ZInput>
          </ZFormItem>
        </div>
      </section>
      <ZCheckbox v-model="form.resumeOnPass" :label="t('accounts.candyCheck.settings.resumeOnPass')" :disabled="loading" />
      <ZCheckbox v-model="form.stopOnUnauthorized" :label="t('accounts.candyCheck.settings.stopOnUnauthorized')" :disabled="loading" />
      <section class="grid gap-3 rounded-z bg-z-fill-quaternary p-3">
        <ZCheckbox v-model="form.pauseOnConsecutive429" :label="t('accounts.candyCheck.settings.pauseOnConsecutive429')" :disabled="loading" />
        <ZCheckbox v-model="form.pauseOnRateLimit" :label="t('accounts.candyCheck.settings.pauseOnRateLimit')" :disabled="loading" />
        <ZFormItem :label="t('accounts.candyCheck.settings.rateLimitCooldownMinutes')">
          <ZInput v-model="form.rateLimitCooldownMinutes" type="number" min="1" max="1440" step="1" :disabled="loading">
            <template #suffix>{{ t('accounts.candyCheck.settings.minutes') }}</template>
          </ZInput>
        </ZFormItem>
      </section>
      <ZFormItem :label="t('accounts.candyCheck.settings.maxConcurrency')">
        <ZInput v-model="form.maxConcurrency" type="number" min="1" max="8" step="1" :disabled="loading" />
      </ZFormItem>
    </ZForm>
    <template #footer>
      <ZButton :disabled="loading" @click="open = false">
        {{ t('common.actions.cancel') }}
      </ZButton>
      <ZButton type="primary" :loading="loading" :disabled="!form" @click="save">
        {{ t('common.actions.save') }}
      </ZButton>
    </template>
  </ZDialog>
</template>
