//! Integration and negative security tests for capability providers, `Requested ∩ Granted`
//! authorization, external resource budgets, and deterministic mocks (`EP-017` / `WI-026`).

use std::sync::Arc;
use std::time::Duration;

use wasma_runtime::{
    ApplicationManifest, CapabilityBudget, CapabilityError, CapabilityExpectation, CapabilityMeter,
    CapabilityRegistry, CapabilityRequest, HostPolicy, MockCapabilityProvider,
};

const HTTP_OUTGOING: &str = "wasi:http/outgoing-handler@0.2.0";
const FS_TYPES: &str = "wasi:filesystem/types@0.2.0";

const APP_YAML: &str = r#"
manifest_version: "1.0"
name: "decision-service"
version: "0.1.0"
kind: http
entrypoint:
  component: "engine"
components:
  - name: "engine"
    source: "engine.wasm"
capabilities:
  wit_interfaces:
    - "wasi:http/outgoing-handler@0.2.0"
    - "wasi:filesystem/types@0.2.0"
limits:
  fuel: 200000
  timeout_ms: 500
  max_external_calls: 2
  max_input_bytes: 32
  max_output_bytes: 32
  max_concurrency: 1
"#;

#[test]
fn requested_capability_not_granted_is_denied_before_provider() {
    let manifest = ApplicationManifest::from_yaml_str(APP_YAML).expect("valid manifest");
    // Host grants HTTP outgoing ONLY — filesystem is NOT granted even though manifest requested it.
    let mut granted = HostPolicy::deny_all();
    granted.allow_wit_interface(HTTP_OUTGOING);
    let effective = manifest.effective_policy(&granted);

    let fs_mock = Arc::new(MockCapabilityProvider::new(FS_TYPES));
    fs_mock.push_ok(b"secret-data");

    let mut registry = CapabilityRegistry::new();
    registry.register(fs_mock.clone());

    let mut meter = CapabilityMeter::new(CapabilityBudget::from_limits(&manifest.limits));
    let err = registry
        .invoke(
            &effective,
            &mut meter,
            &CapabilityRequest::new(FS_TYPES, "read", b"/etc/passwd"),
        )
        .unwrap_err();

    assert_eq!(
        err,
        CapabilityError::Denied {
            interface: FS_TYPES.to_string(),
            operation: "read".to_string(),
        }
    );
    // Provider must never have been invoked.
    assert!(fs_mock.recorded_calls().is_empty());
    assert_eq!(meter.report().calls_executed, 0);
}

#[test]
fn enforces_call_quota_payload_limits_handles_and_timeout() {
    let manifest = ApplicationManifest::from_yaml_str(APP_YAML).expect("valid manifest");
    let mut granted = HostPolicy::deny_all();
    granted.allow_wit_interface(HTTP_OUTGOING);
    let effective = manifest.effective_policy(&granted);

    let http_mock = Arc::new(MockCapabilityProvider::new(HTTP_OUTGOING));
    http_mock.push_ok(b"ok-1");
    http_mock.push_ok(b"this-response-payload-is-way-too-large-for-32-byte-limit");

    let mut registry = CapabilityRegistry::new();
    registry.register(http_mock.clone());

    let mut meter = CapabilityMeter::new(CapabilityBudget::from_limits(&manifest.limits));

    // 1. Oversized input rejected before incrementing call count
    let in_err = registry
        .invoke(
            &effective,
            &mut meter,
            &CapabilityRequest::new(HTTP_OUTGOING, "handle", vec![b'x'; 64]),
        )
        .unwrap_err();
    assert!(matches!(in_err, CapabilityError::InputSizeExceeded { .. }));

    // 2. First valid call succeeds
    let resp = registry
        .invoke(
            &effective,
            &mut meter,
            &CapabilityRequest::new(HTTP_OUTGOING, "handle", b"req-1"),
        )
        .expect("call 1 ok");
    assert_eq!(resp.payload, b"ok-1");

    // 3. Second call exceeds max_output_bytes (32)
    let out_err = registry
        .invoke(
            &effective,
            &mut meter,
            &CapabilityRequest::new(HTTP_OUTGOING, "handle", b"req-2"),
        )
        .unwrap_err();
    assert!(matches!(
        out_err,
        CapabilityError::OutputSizeExceeded { .. }
    ));

    // 4. Third call exceeds max_external_calls (2)
    let quota_err = registry
        .invoke(
            &effective,
            &mut meter,
            &CapabilityRequest::new(HTTP_OUTGOING, "handle", b"req-3"),
        )
        .unwrap_err();
    assert_eq!(
        quota_err,
        CapabilityError::CallQuotaExceeded { max_calls: 2 }
    );

    // 5. Handle limit and timeout enforcement
    for _ in 0..meter.budget().max_open_handles {
        meter.acquire_handle().expect("handle within budget");
    }
    assert!(matches!(
        meter.acquire_handle(),
        Err(CapabilityError::HandleLimitExceeded { .. })
    ));
    meter.release_handle();
    meter.acquire_handle().expect("handle after release");

    assert!(matches!(
        meter.charge_duration(Duration::from_millis(600)),
        Err(CapabilityError::TimeoutExceeded { .. })
    ));
}

#[test]
fn mock_provider_simulates_external_failure_and_asserts_calls() {
    let mut granted = HostPolicy::deny_all();
    granted.allow_wit_operation(HTTP_OUTGOING, "handle");

    let mock = Arc::new(MockCapabilityProvider::new(HTTP_OUTGOING));
    mock.push_ok(b"{\"stock\":5}");
    mock.push_err(CapabilityError::ProviderFailure {
        code: "E_UPSTREAM_503".to_string(),
        message: "inventory unavailable".to_string(),
    });

    let mut registry = CapabilityRegistry::new();
    registry.register(mock.clone());

    let mut meter = CapabilityMeter::new(CapabilityBudget {
        max_external_calls: 5,
        ..CapabilityBudget::default()
    });

    let ok_resp = registry
        .invoke(
            &granted,
            &mut meter,
            &CapabilityRequest::new(HTTP_OUTGOING, "handle", b"sku=A1"),
        )
        .expect("first call ok");
    assert_eq!(ok_resp.payload, b"{\"stock\":5}");

    let err_resp = registry
        .invoke(
            &granted,
            &mut meter,
            &CapabilityRequest::new(HTTP_OUTGOING, "handle", b"sku=B2"),
        )
        .unwrap_err();
    assert!(matches!(
        err_resp,
        CapabilityError::ProviderFailure { ref code, .. } if code == "E_UPSTREAM_503"
    ));

    mock.assert_calls(&[
        CapabilityExpectation {
            interface: HTTP_OUTGOING.to_string(),
            operation: "handle".to_string(),
            expected_payload: Some(b"sku=A1".to_vec()),
        },
        CapabilityExpectation {
            interface: HTTP_OUTGOING.to_string(),
            operation: "handle".to_string(),
            expected_payload: Some(b"sku=B2".to_vec()),
        },
    ])
    .expect("call assertions pass");
}
