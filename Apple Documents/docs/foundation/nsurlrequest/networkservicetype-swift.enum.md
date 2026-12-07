---
title: "NSURLRequest.NetworkServiceType"
path: /documentation/foundation/nsurlrequest/networkservicetype-swift.enum
url: https://developer.apple.com/documentation/foundation/nsurlrequest/networkservicetype-swift.enum
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURLRequest.NetworkServiceType

*Enumeration*

Constants that specify how a request uses network resources.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum NetworkServiceType
```

## Overview

The network service type provides a hint to the operating system about the nature and use of the underlying traffic. This hint enhances the system’s ability to prioritize traffic, determine how quickly it needs to wake up the cellular or Wi-Fi radio, and so on. By providing accurate information, you improve the system’s ability to optimally balance battery life, performance, and other considerations.

Make connections using the [`NSURLRequest.NetworkServiceType.default`](networkservicetype-swift.enum/default.md) service type.

## Topics

### Network service types

- [`NSURLRequest.NetworkServiceType.default`](networkservicetype-swift.enum/default.md) — A service type for standard network traffic.
- [`NSURLRequest.NetworkServiceType.video`](networkservicetype-swift.enum/video.md) — A service type for low-delay tolerant, very low-loss tolerant, inelastic flow, and constant packet rate connections.
- [`NSURLRequest.NetworkServiceType.background`](networkservicetype-swift.enum/background.md) — A service type for high-delay tolerant, high-loss tolerant, elastic flow, and variable size connections.
- [`NSURLRequest.NetworkServiceType.voice`](networkservicetype-swift.enum/voice.md) — A service type for low-delay tolerant, very low-loss tolerant, inelastic flow, and constant packet rate connections.
- [`NSURLRequest.NetworkServiceType.callSignaling`](networkservicetype-swift.enum/callsignaling.md) — A service for low-loss tolerant, inelastic flow, jitter tolerant, short but bursty rate, and variable size connections.
- [`NSURLRequest.NetworkServiceType.responsiveData`](networkservicetype-swift.enum/responsivedata.md) — A service type for medium-delay tolerant, elastic and inelastic flow, bursty, and long-lived connections.
- [`NSURLRequest.NetworkServiceType.avStreaming`](networkservicetype-swift.enum/avstreaming.md) — A service type for medium-delay tolerant, low-medium-loss tolerant, elastic flow, constant packet interval, and variable rate and size connections.
- [`NSURLRequest.NetworkServiceType.responsiveAV`](networkservicetype-swift.enum/responsiveav.md) — A service type for low-delay tolerant, low-to-medium-loss tolerant, elastic flow, variable packet interval, rate, size responsive and time-sensitive connections.
- [`NSURLRequest.NetworkServiceType.voip`](networkservicetype-swift.enum/voip.md) — A service type for VoIP traffic. *(deprecated)*

### Initializers

- [`init(rawValue:)`](networkservicetype-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the service type

- [`networkServiceType`](../nsmutableurlrequest/networkservicetype.md) — The network service type of the connection.
