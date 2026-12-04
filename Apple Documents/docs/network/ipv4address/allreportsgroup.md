---
title: "allReportsGroup"
path: /documentation/network/ipv4address/allreportsgroup
url: https://developer.apple.com/documentation/network/ipv4address/allreportsgroup
kind: property
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# allReportsGroup

*Type Property*

The multicast group for all IGMPv3 reports (224.0.0.22).

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
static let allReportsGroup: IPv4Address
```

## See Also

### Setting Well-Known Addresses

- [`any`](any.md) — The unspecified address (0.0.0.0).
- [`broadcast`](broadcast.md) — The local broadcast address (255.255.255.255).
- [`loopback`](loopback.md) — The device’s loopback address (127.0.0.1).
- [`allHostsGroup`](allhostsgroup.md) — The multicast group for all hosts on the network segment (224.0.0.1).
- [`allRoutersGroup`](allroutersgroup.md) — The multicast group for all routers on the network segment (224.0.0.2).
- [`mdnsGroup`](mdnsgroup.md) — The multicast group for multicast DNS (224.0.0.251).
