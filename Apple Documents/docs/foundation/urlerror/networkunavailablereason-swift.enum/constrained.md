---
title: "URLError.NetworkUnavailableReason.constrained"
path: /documentation/foundation/urlerror/networkunavailablereason-swift.enum/constrained
url: https://developer.apple.com/documentation/foundation/urlerror/networkunavailablereason-swift.enum/constrained
kind: case
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# URLError.NetworkUnavailableReason.constrained

*Case*

A reason that indicates network is unavailable because the user enabled “Low Data Mode” in the Settings app.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
case constrained
```

## Discussion

This reason occurs when the following conditions are true:

- The only available network is cellular.
- The user has enabled “Low Data Mode” option in the Cellular Data Options section of the Settings app.
- The [`URLSessionConfiguration`](../../urlsessionconfiguration.md) property [`allowsConstrainedNetworkAccess`](../../urlsessionconfiguration/allowsconstrainednetworkaccess.md) is [`false`](../../../swift/false.md).

## See Also

### Unavailability reasons

- [`URLError.NetworkUnavailableReason.cellular`](cellular.md) — A reason that indicates network is unavailable because the interface is cellular and cellular network is disabled.
- [`URLError.NetworkUnavailableReason.expensive`](expensive.md) — A reason that indicates network is unavailable because the system marked the interface as expensive.
