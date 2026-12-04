---
title: "nodeLocalNodes"
path: /documentation/network/ipv6address/nodelocalnodes
url: https://developer.apple.com/documentation/network/ipv6address/nodelocalnodes
kind: property
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# nodeLocalNodes

*Type Property*

The multicast address for all local nodes (ff01::1).

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
static let nodeLocalNodes: IPv6Address
```

## See Also

### Setting Well-Known Addresses

- [`any`](any.md) — The unspecified address (::).
- [`broadcast`](broadcast.md) — The unspecified broadcast address (::).
- [`loopback`](loopback.md) — The device’s loopback address (::1).
- [`linkLocalNodes`](linklocalnodes.md) — The multicast address for all link-local nodes (ff02::1).
- [`linkLocalRouters`](linklocalrouters.md) — The multicast address for all link-local routers (ff02::2).
