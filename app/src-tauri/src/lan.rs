//! Which of this PC's addresses the second screen listens on: the one on the home network. The route to the internet
//! is no guide while a VPN is on, because it then leads through the VPN.

use std::net::{IpAddr, Ipv4Addr};

/// A network connection that is up and has a private address.
#[derive(Debug, Clone, Copy)]
struct Link {
    ip: Ipv4Addr,
    /// Leads on to a router.
    gateway: bool,
    /// A real network card rather than a virtual one.
    card: bool,
}

/// The address on the home network: of the connections with a router, a real card before a virtual one, and of equals
/// the one Windows routes through. `None` leaves the choice to the route.
fn home(links: &[Link], routed: Option<IpAddr>) -> Option<IpAddr> {
    links
        .iter()
        .filter(|l| l.gateway && l.ip.is_private())
        .max_by_key(|l| (l.card, routed == Some(IpAddr::V4(l.ip))))
        .map(|l| IpAddr::V4(l.ip))
}

/// This PC's address on its home network, if it has one.
pub(crate) fn private_lan_ip() -> Option<IpAddr> {
    let routed = oj_remote::private_lan_ip();
    home(&links(), routed).or(routed)
}

/// Words in a connection's name or description that mark a VPN or other tunnel.
#[cfg(windows)]
fn tunnel(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    ["vpn", "tap-", "wintun", "wireguard", "tailscale", "zerotier", "tunnel", "nordlynx"]
        .iter()
        .any(|w| name.contains(w))
}

#[cfg(windows)]
fn links() -> Vec<Link> {
    use ipconfig::{IfType, OperStatus};
    let mut out = Vec::new();
    for a in ipconfig::get_adapters().unwrap_or_default() {
        let wired_or_wifi = matches!(a.if_type(), IfType::EthernetCsmacd | IfType::Ieee80211);
        if a.oper_status() != OperStatus::IfOperStatusUp || !wired_or_wifi {
            continue;
        }
        let (name, about) = (a.friendly_name(), a.description());
        if tunnel(name) || tunnel(about) {
            continue;
        }
        let card = !["virtual", "hyper-v", "vethernet", "vmware"]
            .iter()
            .any(|w| name.to_ascii_lowercase().contains(w) || about.to_ascii_lowercase().contains(w));
        let gateway = a.gateways().iter().any(|g| g.is_ipv4() && !g.is_unspecified());
        for ip in a.ip_addresses() {
            if let IpAddr::V4(ip) = *ip {
                out.push(Link { ip, gateway, card });
            }
        }
    }
    out
}

/// Real cards are the ones with a device behind them; tunnels have none [I: how the Linux kernel lays out
/// `/sys/class/net`].
#[cfg(unix)]
fn links() -> Vec<Link> {
    let routes = std::fs::read_to_string("/proc/net/route").unwrap_or_default();
    let routed: Vec<&str> = routes
        .lines()
        .skip(1)
        .filter_map(|l| {
            let mut f = l.split_whitespace();
            let (name, destination) = (f.next()?, f.next()?);
            (destination == "00000000").then_some(name)
        })
        .collect();
    let mut out = Vec::new();
    let Ok(networks) = sysinfo::Networks::new_with_refreshed_list() else { return out };
    for (name, data) in &networks {
        if !std::path::Path::new("/sys/class/net").join(name).join("device").exists() {
            continue;
        }
        for net in data.ip_networks() {
            if let IpAddr::V4(ip) = net.addr {
                out.push(Link { ip, gateway: name.to_str().is_some_and(|n| routed.contains(&n)), card: true });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(last: u8, gateway: bool, card: bool) -> Link {
        Link { ip: Ipv4Addr::new(192, 168, 1, last), gateway, card }
    }

    #[test]
    fn the_home_network_beats_the_route_through_a_vpn() {
        let vpn = Some(IpAddr::from([10, 8, 0, 2]));
        // A host-only virtual network has no router; a virtual one with a router comes after a real card.
        let links = [link(1, false, false), link(2, true, false), link(3, true, true)];
        assert_eq!(home(&links, vpn), Some(IpAddr::from([192, 168, 1, 3])));
        assert_eq!(home(&links[..2], vpn), Some(IpAddr::from([192, 168, 1, 2])));
        // Between two real cards the one in use wins.
        let both = [link(4, true, true), link(5, true, true)];
        for n in [4, 5] {
            assert_eq!(home(&both, Some(IpAddr::from([192, 168, 1, n]))), Some(IpAddr::from([192, 168, 1, n])));
        }
        assert_eq!(home(&links[..1], vpn), None);
    }

    #[cfg(windows)]
    #[test]
    fn vpn_adapters_are_known_by_their_names() {
        for name in ["TAP-Windows Adapter V9", "WireGuard Tunnel", "ProtonVPN", "Tailscale Tunnel", "NordLynx Tunnel"] {
            assert!(tunnel(name), "{name}");
        }
        for name in ["Ethernet", "Wi-Fi", "Realtek PCIe GbE Family Controller", "Intel(R) Wi-Fi 6 AX200 160MHz"] {
            assert!(!tunnel(name), "{name}");
        }
    }
}
