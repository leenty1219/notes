---
title: "interface"
path: /documentation/network/ipv4address/interface
url: https://developer.apple.com/documentation/network/ipv4address/interface
kind: property
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# interface

*Instance Property*

The interface associated with this address.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
let interface: NWInterface?
```

## See Also

### Inspecting Address Properties

- [`rawValue`](rawvalue.md) — The raw data of an IPv4 address.
- [`isLinkLocal`](islinklocal.md) — A Boolean indicating whether this address is in a link-local range.
- [`isLoopback`](isloopback.md) — A Boolean indicating whether this address is a loopback address for the local device.
- [`isMulticast`](ismulticast.md) — A Boolean indicating whether this address is a multicast address.
