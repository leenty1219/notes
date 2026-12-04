---
title: "AVPlayerLooper.Status"
path: /documentation/avfoundation/avplayerlooper/status-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avplayerlooper/status-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# AVPlayerLooper.Status

*Enumeration*

Status constants that indicate whether a looper can successfully perform looping playback.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
enum Status
```

## Topics

### Status values

- [`AVPlayerLooper.Status.unknown`](status-swift.enum/unknown.md) — The status isn’t known.
- [`AVPlayerLooper.Status.ready`](status-swift.enum/ready.md) — The looper is ready to perform looping playback.
- [`AVPlayerLooper.Status.failed`](status-swift.enum/failed.md) — The looper isn’t able to perform looping playback due to an error.
- [`AVPlayerLooper.Status.cancelled`](status-swift.enum/cancelled.md) — The app canceled looping on the player.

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

### Observing looping state

- [`loopCount`](loopcount.md) — The number of times the object played the media.
- [`status`](status-swift.property.md) — A status that indicates the object’s ability to loop playback.
