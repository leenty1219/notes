---
title: "URLSessionConfiguration.MultipathServiceType.aggregate"
path: /documentation/foundation/urlsessionconfiguration/multipathservicetype-swift.enum/aggregate
url: https://developer.apple.com/documentation/foundation/urlsessionconfiguration/multipathservicetype-swift.enum/aggregate
kind: case
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# URLSessionConfiguration.MultipathServiceType.aggregate

*Case*

A service that aggregates the capacities of other Multipath options in an attempt to increase throughput and minimize latency.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
case aggregate
```

## Discussion

This option is available only for experimentation. Specify it for connections that use cellular data. You must also set the [`Multipath Entitlement`](../../../bundleresources/entitlements/com.apple.developer.networking.multipath.md) in the Xcode Capabilities pane for your app.

To enable the aggregation mode, open the Settings app on your development iPhone and navigate to Developer, and then turn on Multipath Networking.

Multipath Aggregation requires an iOS device in Developer mode with a cellular connection running iOS 11.0 or later.

> **Note**
>
>  Setting this option will use a considerable amount of cellular data.

## See Also

### Service types

- [`URLSessionConfiguration.MultipathServiceType.none`](none.md) — The default service type indicating that Multipath TCP should not be used.
- [`URLSessionConfiguration.MultipathServiceType.handover`](handover.md) — A Multipath TCP service that provides seamless handover between Wi-Fi and cellular in order to preserve the connection.
- [`URLSessionConfiguration.MultipathServiceType.interactive`](interactive.md) — A service whereby Multipath TCP attempts to use the lowest-latency interface.
