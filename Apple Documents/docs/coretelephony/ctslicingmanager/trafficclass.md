---
title: "CTSlicingManager.TrafficClass"
path: /documentation/coretelephony/ctslicingmanager/trafficclass
url: https://developer.apple.com/documentation/coretelephony/ctslicingmanager/trafficclass
kind: enum
module: Core Telephony
platforms: "iOS 26.3+, iPadOS 26.3+, Mac Catalyst 26.3+"
---

# CTSlicingManager.TrafficClass

*Enumeration*

Quality-of-service classes for routing network traffic.

**Availability:** iOS 26.3+, iPadOS 26.3+, Mac Catalyst 26.3+

```swift
enum TrafficClass
```

## Discussion

The `TrafficClass` enumeration represents different quality-of-service (QoS) levels that the network uses to prioritize and route traffic. Each traffic class has specific characteristics optimized for different types of network communication.

The system automatically assigns traffic classes based on the active network slice and the type of transmitted traffic.

## Topics

### Traffic classes

- [`CTSlicingManager.TrafficClass.any`](trafficclass/any.md) — A traffic class for general-purpose network traffic without specific QoS requirements.
- [`CTSlicingManager.TrafficClass.background`](trafficclass/background.md) — A traffic class for non-urgent background data transfers.
- [`CTSlicingManager.TrafficClass.responsiveData`](trafficclass/responsivedata.md) — A traffic class for interactive data that requires quick response times.
- [`CTSlicingManager.TrafficClass.avStreaming`](trafficclass/avstreaming.md) — A traffic class for audio and video streaming.
- [`CTSlicingManager.TrafficClass.responsiveAV`](trafficclass/responsiveav.md) — A traffic class for real-time audio and video communication.
- [`CTSlicingManager.TrafficClass.video`](trafficclass/video.md) — A traffic class for video data transmission.
- [`CTSlicingManager.TrafficClass.voice`](trafficclass/voice.md) — A traffic class for voice communication with highest priority and lowest latency.
- [`CTSlicingManager.TrafficClass.signaling`](trafficclass/signaling.md) — A traffic class for network signaling and control messages.

### Traffic class information

- [`description`](trafficclass/description.md) — A string representation of the traffic class.

## Relationships

### Conforms To

- [`CaseIterable`](../../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
