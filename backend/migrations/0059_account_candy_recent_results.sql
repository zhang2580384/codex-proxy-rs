-- 账号糖果检测保留最近 5 次结果
alter table account_candy_check_states
  add column recent_results jsonb not null default '[]'::jsonb;
