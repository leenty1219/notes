---
title: "AVPlayer.NetworkResourcePriority"
path: /documentation/avfoundation/avplayer/networkresourcepriority-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avplayer/networkresourcepriority-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AVPlayer.NetworkResourcePriority

*Enumeration*

This defines the network resource priority for a player.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum NetworkResourcePriority
```

## Topics

### Priorities

- [`AVPlayer.NetworkResourcePriority.default`](networkresourcepriority-swift.enum/default.md) — The default priority level given to a player for loading network resources. Use this when the player requires an optimal level of network resources and streaming in high-quality resolution is ideal. Players with AVPlayerNetworkResourcePr...
- [`AVPlayer.NetworkResourcePriority.high`](networkresourcepriority-swift.enum/high.md) — Indicates a high priority level for loading network resources. Use this when the player requires a high level of network resources and streaming in high-quality resolution is crucial. This player will take precedence over other lower pri...
- [`AVPlayer.NetworkResourcePriority.low`](networkresourcepriority-swift.enum/low.md) — Indicates a low priority level for loading network resources. Use this when the player requires minimal network bandwidth and streaming in high-quality resolution is not crucial. Other players with higher priority will take precedence ov...

### Initializers

- [`init(rawValue:)`](networkresourcepriority-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring the network resource priority

- [`networkResourcePriority`](networkresourcepriority-swift.property.md) — Indicates the priority of this player for network bandwidth resource distribution.
