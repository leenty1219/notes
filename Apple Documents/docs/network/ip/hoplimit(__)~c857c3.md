---
title: "hopLimit(_:)"
path: /documentation/network/ip/hoplimit(_:)
url: https://developer.apple.com/documentation/network/ip/hoplimit(_:)
kind: method
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# hopLimit(_:)

*Instance Method*

Configure the IP hop limit.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func hopLimit(_ limit: UInt8) -> IP
```

## Parameters

- `limit`: The hop limit.

## Discussion

Equivalent to `IP_TTL` for IPv4 and `IPV6_HOPLIMIT` for IPv6.
