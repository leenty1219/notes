---
title: "asIPv4"
path: /documentation/network/ipv6address/asipv4
url: https://developer.apple.com/documentation/network/ipv6address/asipv4
kind: property
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# asIPv4

*Instance Property*

Extracts the IPv4 address contained within the IPv6 address, if the IPv6 address is an IPv4-mapped or IPv4-compatible address.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
var asIPv4: IPv4Address? { get }
```

## See Also

### Creating Addresses

- [`init(_:)`](init(__)~00a2b9.md) — Initializes an IPv6 address with a string.
- [`init(_:_:)`](init(____)~2e71c0.md) — Initializes an IPv6 address with data.
