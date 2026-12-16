<script setup lang="ts">
import type { Account, AccountCandyCheckSettings, AccountCandyCheckState, AccountCandyCheckStatus } from '@/api'
import { ZButton, ZSwitch } from '@codex-proxy/ui'
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { runAccountCandyCheck, setAccountCandyCheckEnabled } from '@/api'
import { useAsyncAction } from '@/composables/useAsyncAction'

const props = defineProps<{
  account: Account
  state?: AccountCandyCheckState
  settings?: AccountCandyCheckSettings
}>()
const emit = defineEmits<{ changed: [] }>()
const { t } = useI18n({ useScope: 'global' })
const { loading, run } = useAsyncAction()

const supported = computed(() => props.account.provider === 'openai')
const enabled = computed(() => props.state?.enabled ?? props.settings?.defaultEnabled ?? true)
const statusText = computed(() => {
  if (!enabled.value)
    return t('accounts.candyCheck.notEnabled')
  if (!props.state || props.state.status === 'idle')
    return t('accounts.candyCheck.notChecked')
  switch (props.state.status) {
    case 'passed':
      return t('accounts.candyCheck.passed')
    case 'failed':
      return t('accounts.candyCheck.failed')
    case 'error':
      return t('accounts.candyCheck.error')
    case 'unauthorized':
      return t('accounts.candyCheck.unauthorized')
    case 'rate_limited':
      return t('accounts.candyCheck.rate_limited')
    default:
      return t('accounts.candyCheck.notChecked')
  }
})
const detail = computed(() => {
  const state = props.state
  if (!state)
    return ''
  if (state.stopReason === 'unauthorized')
    return t('accounts.candyCheck.stoppedUnauthorized')
  if (state.pausedScheduling)
    return t('accounts.candyCheck.pausedScheduling')
  if (state.lastError) {
    return state.lastError.length > 80
      ? `${state.lastError.slice(0, 80)}…`
      : state.lastError
  }
  return ''
})
const statusClass = computed(() => {
  if (!enabled.value)
    return 'text-z-text-quaternary'
  switch (props.state?.status) {
    case 'passed':
      return 'text-z-success-text'
    case 'failed':
    case 'error':
    case 'unauthorized':
    case 'rate_limited':
      return 'text-z-error-text'
    default:
      return 'text-z-text-secondary'
  }
})
const recentSlots = computed<Array<AccountCandyCheckStatus | null>>(() => {
  const records = (props.state?.recentResults ?? []).slice(-5)
  const placeholders = Array.from<null>({ length: 5 - records.length }).fill(null)
  return [
    ...placeholders,
    ...records.map(record => record.status),
  ]
})

function resultClass(status: AccountCandyCheckStatus | null) {
  switch (status) {
    case 'passed':
      return 'bg-z-success'
    case 'failed':
    case 'error':
    case 'unauthorized':
      return 'bg-z-error'
    case 'rate_limited':
      return 'bg-z-warning'
    default:
      return 'bg-z-fill-secondary'
  }
}

async function toggle(value: boolean | string | number) {
  if (loading.value)
    return
  await run(async () => {
    await setAccountCandyCheckEnabled([props.account.id], Boolean(value))
    emit('changed')
  })
}

async function checkNow() {
  await run(async () => {
    await runAccountCandyCheck([props.account.id])
    emit('changed')
  })
}
</script>

<template>
  <div v-if="supported" class="flex min-w-0 flex-col gap-1.5">
    <div class="flex min-w-0 items-center gap-2">
      <ZSwitch
        :model-value="enabled"
        size="small"
        :aria-label="t('accounts.candyCheck.enable')"
        :disabled="loading"
        @update:model-value="toggle"
      />
      <span class="min-w-0 truncate text-z-xs" :class="statusClass">{{ statusText }}</span>
    </div>
    <div class="flex items-center gap-1" role="img" :aria-label="t('accounts.candyCheck.recent')">
      <span
        v-for="(status, index) in recentSlots"
        :key="index"
        class="h-2 w-2 rounded-xs"
        :class="resultClass(status)"
        aria-hidden="true"
      />
    </div>
    <div class="flex min-w-0 items-center gap-2">
      <ZButton variant="plain" size="small" class="h-5! px-1 text-z-xs" :loading="loading" :disabled="loading" @click="checkNow">
        {{ t('accounts.candyCheck.run') }}
      </ZButton>
      <span v-if="detail" class="min-w-0 truncate text-z-xs text-z-error-text">{{ detail }}</span>
    </div>
  </div>
  <span v-else class="text-z-text-quaternary">—</span>
</template>
