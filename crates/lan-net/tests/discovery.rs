//! Manual test: needs multicast mDNS on the machine/network.
//! Run with: cargo test -p lan-net --test discovery -- --ignored --nocapture

use lan_net::config::LanConfig;
use lan_net::discovery;
use std::time::Duration;

#[test]
#[ignore]
fn advertised_host_is_discovered() {
    let config = LanConfig::new("com.example.echo", "Echo", "_echo._tcp").with_port(18787);
    let host_id = "22222222-2222-2222-2222-222222222222";
    let advertiser = discovery::advertise(&config, host_id, "Discovery Tester").unwrap();
    let found = discovery::discover(&config, Duration::from_secs(4)).unwrap();
    advertiser.shutdown();
    assert!(
        found.iter().any(|h| h.host_id == host_id),
        "expected {host_id} in {found:?}"
    );
}
