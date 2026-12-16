import type { RequestOptions } from '../../request'
import request from '../../request'

export interface AccountCandyCheckSettings {
  model: string
  reasoningEffort: string
  intervalMinutes: number
  requestTimeoutSeconds: number
  defaultEnabled: boolean
  pauseOnWrongAnswer: boolean
  wrongAnswerThreshold: number
  wrongAnswerRetrySeconds: number
  pauseOnRequestError: boolean
  requestErrorThreshold: number
  requestErrorRetrySeconds: number
  resumeOnPass: boolean
  stopOnUnauthorized: boolean
  pauseOnConsecutive429: boolean
  pauseOnRateLimit: boolean
  rateLimitCooldownMinutes: number
  maxConcurrency: number
}

export type AccountCandyCheckStatus = 'idle' | 'passed' | 'failed' | 'error' | 'unauthorized' | 'rate_limited'

export interface AccountCandyCheckRecord {
  status: AccountCandyCheckStatus
  checkedAt: string
  checkedAtDisplay: string
}

export interface AccountCandyCheckState {
  accountId: string
  enabled: boolean
  status: AccountCandyCheckStatus
  stopReason: string | null
  lastCheckedAt: string | null
  lastCheckedAtDisplay: string | null
  lastPassedAt: string | null
  lastPassedAtDisplay: string | null
  consecutiveWrongAnswers: number
  consecutiveRequestErrors: number
  consecutive401: number
  consecutive429: number
  lastError: string | null
  lastAnswer: string | null
  recentResults: AccountCandyCheckRecord[]
  pausedScheduling: boolean
  nextCheckAt: string | null
  nextCheckAtDisplay: string | null
  updatedAt: string
  updatedAtDisplay: string
}

export interface AccountCandyCheckOutcome {
  accountId: string
  passed: boolean
  state: AccountCandyCheckState
}

interface AccountCandyCheckStatesResponse {
  states: AccountCandyCheckState[]
}

interface AccountCandyCheckRunResponse {
  outcomes: AccountCandyCheckOutcome[]
}

export function getAccountCandyCheckSettings(options: RequestOptions = {}) {
  return request<{ settings: AccountCandyCheckSettings }>({
    url: '/api/admin/accounts/candy-check/settings',
    method: 'GET',
    ...options,
  })
}

export function updateAccountCandyCheckSettings(settings: AccountCandyCheckSettings, options: RequestOptions = {}) {
  return request<{ settings: AccountCandyCheckSettings }>({
    url: '/api/admin/accounts/candy-check/settings',
    method: 'POST',
    data: settings,
    ...options,
  })
}

export function getAccountCandyCheckStates(options: RequestOptions = {}) {
  return request<AccountCandyCheckStatesResponse>({
    url: '/api/admin/accounts/candy-check/states',
    method: 'GET',
    ...options,
  })
}

export function setAccountCandyCheckEnabled(accountIds: string[], enabled: boolean, options: RequestOptions = {}) {
  return request<AccountCandyCheckStatesResponse>({
    url: '/api/admin/accounts/candy-check/enable',
    method: 'POST',
    data: { accountIds, enabled },
    ...options,
  })
}

export function runAccountCandyCheck(accountIds: string[], options: RequestOptions = {}) {
  return request<AccountCandyCheckRunResponse>({
    url: '/api/admin/accounts/candy-check/run',
    method: 'POST',
    data: { accountIds },
    ...options,
  })
}
