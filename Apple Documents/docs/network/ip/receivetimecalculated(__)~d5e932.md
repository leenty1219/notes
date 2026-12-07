---
title: "receiveTimeCalculated(_:)"
path: /documentation/network/ip/receivetimecalculated(_:)
url: https://developer.apple.com/documentation/network/ip/receivetimecalculated(_:)
kind: method
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# receiveTimeCalculated(_:)

*Instance Method*

Configure IP to calculate receive time for inbound packets.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func receiveTimeCalculated(_ calculateReceiveTime: Bool) -> IP
```

## Parameters

- `calculateReceiveTime`: True to calculate receive time, false otherwise.
