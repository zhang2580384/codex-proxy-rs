-- 账号糖果检测：全局设置与逐账号状态
create table account_candy_check_settings (
  id smallint primary key default 1,
  settings jsonb not null,
  updated_at timestamptz not null default now(),
  constraint account_candy_check_settings_singleton_ck check (id = 1)
);

create table account_candy_check_states (
  account_id text primary key references provider_accounts(id) on delete cascade,
  enabled boolean not null,
  status text not null,
  stop_reason text,
  last_checked_at timestamptz,
  last_passed_at timestamptz,
  consecutive_wrong_answers integer not null default 0,
  consecutive_request_errors integer not null default 0,
  consecutive_401 integer not null default 0,
  consecutive_429 integer not null default 0,
  last_error text,
  last_answer text,
  paused_scheduling boolean not null default false,
  next_check_at timestamptz,
  updated_at timestamptz not null default now()
);

-- 到期检测按 next_check_at 扫描启用的检测
create index account_candy_check_states_next_check_idx
  on account_candy_check_states (next_check_at)
  where enabled;
