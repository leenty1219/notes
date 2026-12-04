---
title: "init(_:_:)"
path: /documentation/network/ipv4address/init(_:_:)
url: https://developer.apple.com/documentation/network/ipv4address/init(_:_:)
kind: init
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# init(_:_:)

*Initializer*

Initializes an IPv4 address with data.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
init?(_ rawValue: Data, _ interface: NWInterface? = nil)
```

## Discussion

The provided data is expected to be an IPv4 address of 4 bytes.

## See Also

### Creating Addresses

- [`init(_:)`](init(__)~00a2b9.md) — Initializes an IPv4 address with a string.
