---
title: "URLSessionConfiguration.MultipathServiceType"
path: /documentation/foundation/urlsessionconfiguration/multipathservicetype-swift.enum
url: https://developer.apple.com/documentation/foundation/urlsessionconfiguration/multipathservicetype-swift.enum
kind: enum
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# URLSessionConfiguration.MultipathServiceType

*Enumeration*

Constants that specify the type of service that Multipath TCP uses.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
enum MultipathServiceType
```

## Mentioned in

- [Improving network reliability using Multipath TCP](../improving-network-reliability-using-multipath-tcp.md)

## Topics

### Service types

- [`URLSessionConfiguration.MultipathServiceType.none`](multipathservicetype-swift.enum/none.md) — The default service type indicating that Multipath TCP should not be used.
- [`URLSessionConfiguration.MultipathServiceType.handover`](multipathservicetype-swift.enum/handover.md) — A Multipath TCP service that provides seamless handover between Wi-Fi and cellular in order to preserve the connection.
- [`URLSessionConfiguration.MultipathServiceType.interactive`](multipathservicetype-swift.enum/interactive.md) — A service whereby Multipath TCP attempts to use the lowest-latency interface.
- [`URLSessionConfiguration.MultipathServiceType.aggregate`](multipathservicetype-swift.enum/aggregate.md) — A service that aggregates the capacities of other Multipath options in an attempt to increase throughput and minimize latency.

### Initializers

- [`init(rawValue:)`](multipathservicetype-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Supporting Multipath TCP

- [Improving network reliability using Multipath TCP](../improving-network-reliability-using-multipath-tcp.md) — Use the available radios in iOS devices to improve your app’s network reliability and performance.
- [`multipathServiceType`](multipathservicetype-swift.property.md) — A service type that specifies the Multipath TCP connection policy for transmitting data over Wi-Fi and cellular interfaces.
- [`Multipath Entitlement`](../../bundleresources/entitlements/com.apple.developer.networking.multipath.md) — A Boolean value indicating whether your app may use Multipath protocols to seamlessly transition between Wi-Fi and cellular networks.
