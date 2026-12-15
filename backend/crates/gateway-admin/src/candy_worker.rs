//! 糖果检测周期任务

use std::{sync::Arc, time::Duration};

use gateway_core::task::{
    ScheduledTask, WorkerContribution, WorkerCycleContext, WorkerId, WorkerKind,
    WorkerLeaseRequest, WorkerRegistration, WorkerRunnable, WorkerSchedule, WorkerTaskError,
};

use crate::model::AdminError;
use crate::use_case::candy_check::CandyCheckService;

/// worker 周期；到期的账号由服务按自己的重试时间决定是否检测
pub const CANDY_CHECK_INTERVAL: Duration = Duration::from_secs(30);
const CANDY_CHECK_WORKER_OWNER: &str = "account-candy-check";
const WORKER_INITIAL_BACKOFF: Duration = Duration::from_secs(1);
const WORKER_MAXIMUM_BACKOFF: Duration = Duration::from_secs(60);
const WORKER_LEASE_TTL: Duration = Duration::from_secs(15 * 60);
const WORKER_LEASE_RENEWAL: Duration = Duration::from_secs(5 * 60);

pub struct CandyCheckTask {
    service: Arc<dyn CandyCheckService>,
}

impl CandyCheckTask {
    pub fn new(service: Arc<dyn CandyCheckService>) -> Self {
        Self { service }
    }

    pub(crate) fn into_worker(self) -> Result<WorkerContribution, AdminError> {
        let id = WorkerId::try_new(WorkerKind::AccountCandyCheck, CANDY_CHECK_WORKER_OWNER)
            .map_err(|_| AdminError::internal("糖果检测 Worker ID 不合法"))?;
        let schedule = WorkerSchedule::try_new(
            CANDY_CHECK_INTERVAL,
            WORKER_INITIAL_BACKOFF,
            WORKER_MAXIMUM_BACKOFF,
            WORKER_LEASE_TTL,
            WORKER_LEASE_RENEWAL,
        )
        .map_err(|_| AdminError::internal("糖果检测 Worker 调度配置不合法"))?;
        let lease = WorkerLeaseRequest::try_new(id.clone(), WORKER_LEASE_TTL)
            .map_err(|_| AdminError::internal("糖果检测 Worker 租约配置不合法"))?;
        let registration = WorkerRegistration::try_new(
            id,
            WorkerRunnable::Scheduled {
                schedule,
                lease: Some(lease),
                task: Box::new(self),
            },
        )
        .map_err(|_| AdminError::internal("糖果检测 Worker 注册信息不合法"))?;
        Ok(WorkerContribution::Registration(registration))
    }
}

impl ScheduledTask for CandyCheckTask {
    fn run_cycle(
        &self,
        context: WorkerCycleContext,
    ) -> futures::future::BoxFuture<'_, Result<(), WorkerTaskError>> {
        Box::pin(async move {
            context
                .cancellation()
                .run_until_cancelled(async {
                    if let Err(error) = self.service.run_due().await {
                        tracing::warn!(error = %error, "糖果检测周期执行失败");
                    }
                })
                .await;
            Ok(())
        })
    }
}
