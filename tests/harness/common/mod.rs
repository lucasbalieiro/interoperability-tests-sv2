//! Shared setup for harness self-tests.

use std::net::SocketAddr;

use integration_tests_sv2::mocks::{MockServer, ServerSetupConnection};
use interoperability_tests_sv2::{
    app_type::AppType,
    endpoint::Endpoint,
    scenarios::{mining_server, ScenarioFn},
};
use stratum_apps::stratum_core::common_messages_sv2::Protocol;

/// Builds an endpoint with the identity used by harness scenarios.
pub fn endpoint(address: SocketAddr, app_type: AppType) -> Endpoint {
    Endpoint {
        addr: address,
        app_type,
        user_identity: "interoperability_tests_sv2".to_string(),
    }
}

/// Starts a mock that accepts the Mining Protocol with no setup flags.
pub async fn mock_mining_server(address: SocketAddr) -> MockServer {
    MockServer::new(
        address,
        Some(ServerSetupConnection::new([(Protocol::MiningProtocol, 0)])),
    )
    .await
}

/// Returns the mining-server scenario registered under exactly `id`.
pub fn mining_scenario(id: &str) -> ScenarioFn {
    mining_server()
        .into_iter()
        .find_map(|(name, scenario)| (name.split(' ').next() == Some(id)).then_some(scenario))
        .unwrap_or_else(|| panic!("{id} is registered in the mining server suite"))
}
