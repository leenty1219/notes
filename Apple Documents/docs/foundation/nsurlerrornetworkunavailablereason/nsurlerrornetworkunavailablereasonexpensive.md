---
title: "NSURLErrorNetworkUnavailableReasonExpensive"
path: /documentation/foundation/nsurlerrornetworkunavailablereason/nsurlerrornetworkunavailablereasonexpensive
url: https://developer.apple.com/documentation/foundation/nsurlerrornetworkunavailablereason/nsurlerrornetworkunavailablereasonexpensive
kind: case
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NSURLErrorNetworkUnavailableReasonExpensive

*Enumeration Case*

A reason that indicates network is unavailable because the system marked the interface as expensive.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```occ
NSURLErrorNetworkUnavailableReasonExpensive
```

## Discussion

The system determines what constitutes “expensive” based on the nature of the network interface and other factors. iOS 13 considers most cellular networks and personal hotspots expensive, but this may change in the future.

This reason occurs when the following conditions are true:

- The only available network interfaces are expensive.
- The [`URLSessionConfiguration`](../urlsessionconfiguration.md) property [`allowsExpensiveNetworkAccess`](../urlsessionconfiguration/allowsexpensivenetworkaccess.md) is [`false`](../../swift/false.md).

## See Also

### Unavailability reasons

- [`NSURLErrorNetworkUnavailableReasonCellular`](nsurlerrornetworkunavailablereasoncellular.md) — A reason that indicates network is unavailable because the interface is cellular and cellular network is disabled.
- [`NSURLErrorNetworkUnavailableReasonConstrained`](nsurlerrornetworkunavailablereasonconstrained.md) — A reason that indicates network is unavailable because the user enabled “Low Data Mode” in the Settings app.
