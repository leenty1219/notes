---
title: "AVPlayerItem.Status"
path: /documentation/avfoundation/avplayeritem/status-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/status-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVPlayerItem.Status

*Enumeration*

The statuses for a player item.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum Status
```

## Topics

### Player item statuses

- [`AVPlayerItem.Status.unknown`](status-swift.enum/unknown.md) — The item’s status is unknown.
- [`AVPlayerItem.Status.readyToPlay`](status-swift.enum/readytoplay.md) — The item is ready to play.
- [`AVPlayerItem.Status.failed`](status-swift.enum/failed.md) — The item no longer plays due to an error.

### Initializers

- [`init(rawValue:)`](status-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Determining readiness

- [`status`](status-swift.property.md) — The status of the player item.
- [`error`](error.md) — The error that caused the player item to fail.
