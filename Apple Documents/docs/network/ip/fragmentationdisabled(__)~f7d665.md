---
title: "fragmentationDisabled(_:)"
path: /documentation/network/ip/fragmentationdisabled(_:)
url: https://developer.apple.com/documentation/network/ip/fragmentationdisabled(_:)
kind: method
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# fragmentationDisabled(_:)

*Instance Method*

Configure IP to disable fragmentation on outgoing packets.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func fragmentationDisabled(_ dontFragment: Bool) -> IP
```

## Parameters

- `dontFragment`: True to disable fragmentation, false otherwise.

## Discussion

Equivalent to `IP_DONTFRAG` for IPv4 and `IPV6_DONTFRAG` for IPv6.
