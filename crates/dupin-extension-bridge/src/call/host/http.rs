use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use dupin_broker::{Method, Request, Scope};
use dupin_extension_http as http;
use dupin_host_services::effects::Handler;

use super::Host;
use crate::Failure;
use crate::call::http::FetchRequest;

impl Handler<FetchRequest> for Host<'_> {
    fn handle(&self, FetchRequest(request): FetchRequest) -> Result<http::Response, Failure> {
        let method = Method::ALL
            .into_iter()
            .find(|method| method.as_str() == request.method.as_str())
            .ok_or_else(|| {
                Failure::invalid(format!("`{}` isn't a supported method", request.method.as_str()))
            })?;
        let permit = self.session.permit(
            &Request::Http {
                url: request.url.clone(),
                method,
            },
            self.asker,
        )?;
        let Scope::Http { origin, methods } = permit.scope() else {
            return Err(Failure::new("failed", "the permit doesn't name an origin"));
        };
        let origin = http::Origin::parse(&origin.to_string()).map_err(Failure::invalid)?;
        let methods = methods
            .iter()
            .filter_map(|method| http::Method::parse(method.as_str()).ok())
            .collect();
        let scope = http::HttpScope::new(vec![http::HttpRule { origin, methods }]);
        let cancel = http::CancelToken::new();
        self.session.effect(&permit, self.asker, |authority| {
            with_cancel(&cancel, self.deadline, self.asker.ended, || {
                self.session
                    .bridge
                    .services
                    .http
                    .fetch(request, &scope, &cancel, authority)
            })
            .map_err(|error| Failure::new(error.code(), error.to_string()))
        })
    }
}

fn with_cancel<T>(
    cancel: &http::CancelToken,
    deadline: Instant,
    cancelled: &AtomicBool,
    fetch: impl FnOnce() -> T,
) -> T {
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                if cancelled.load(Ordering::Relaxed) || Instant::now() >= deadline {
                    cancel.cancel();
                    return;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        });
        let result = fetch();
        done.store(true, Ordering::Relaxed);
        result
    })
}
