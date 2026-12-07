---
title: "rawValue"
path: /documentation/network/ipaddress/rawvalue
url: https://developer.apple.com/documentation/network/ipaddress/rawvalue
kind: property
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# rawValue

*Instance Property*

The raw data of an IP address.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
var rawValue: Data { get }
```

## See Also

### Inspecting Address Properties

- [`interface`](interface.md) — The interface associated with this address, such as the IPv6 scoped interface.
- [`isLinkLocal`](islinklocal.md) — A Boolean indicating whether this address is in a link-local range.
- [`isLoopback`](isloopback.md) — A Boolean indicating whether this address is a loopback address for the local device.
- [`isMulticast`](ismulticast.md) — A Boolean indicating whether this address is a multicast address.
