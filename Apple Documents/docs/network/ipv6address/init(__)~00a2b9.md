---
title: "init(_:)"
path: /documentation/network/ipv6address/init(_:)
url: https://developer.apple.com/documentation/network/ipv6address/init(_:)
kind: init
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# init(_:)

*Initializer*

Initializes an IPv6 address with a string.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
init?(_ string: String)
```

## Discussion

The provided string will be interpreted as an IPv6 address. If the string cannot be interpreted as an IPv6 address, the initialization will fail.

## See Also

### Creating Addresses

- [`init(_:_:)`](init(____)~2e71c0.md) — Initializes an IPv6 address with data.
- [`asIPv4`](asipv4.md) — Extracts the IPv4 address contained within the IPv6 address, if the IPv6 address is an IPv4-mapped or IPv4-compatible address.
