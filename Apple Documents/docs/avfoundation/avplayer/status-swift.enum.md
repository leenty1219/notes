---
title: "AVPlayer.Status"
path: /documentation/avfoundation/avplayer/status-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avplayer/status-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVPlayer.Status

*Enumeration*

Status values that indicate whether a player can successfully play media.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum Status
```

## Topics

### Status values

- [`AVPlayer.Status.unknown`](status-swift.enum/unknown.md) — A value that indicates a player hasn’t attempted to load media for playback.
- [`AVPlayer.Status.readyToPlay`](status-swift.enum/readytoplay.md) — A value that indicates the player is ready to media.
- [`AVPlayer.Status.failed`](status-swift.enum/failed.md) — A value that indicates the player can no longer play media due to an error.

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

### Determining player readiness

- [`status`](status-swift.property.md) — A value that indicates the readiness of a player object for playback.
- [`error`](error.md) — An error that caused a failure.
