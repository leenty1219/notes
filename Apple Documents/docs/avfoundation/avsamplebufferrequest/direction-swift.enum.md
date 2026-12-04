---
title: "AVSampleBufferRequest.Direction"
path: /documentation/avfoundation/avsamplebufferrequest/direction-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrequest/direction-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVSampleBufferRequest.Direction

*Enumeration*

The modes that describe the buffer request direction.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum Direction
```

## Topics

### Buffer direction

- [`AVSampleBufferRequest.Direction.forward`](direction-swift.enum/forward.md) — The number of following samples may be zero or greater.
- [`AVSampleBufferRequest.Direction.none`](direction-swift.enum/none.md) — A single sample will be loaded.
- [`AVSampleBufferRequest.Direction.reverse`](direction-swift.enum/reverse.md) — The number of previous samples may be zero or greater.

### Initializers

- [`init(rawValue:)`](direction-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring sample buffer request parameters

- [`direction`](direction-swift.property.md) — The buffer sample direction.
- [`limitCursor`](limitcursor.md) — The limiting position for sample loading.
- [`maxSampleCount`](maxsamplecount.md) — The maximum number of samples to load.
- [`mode`](mode-swift.property.md) — The sample buffer request mode.
- [`AVSampleBufferRequest.Mode`](mode-swift.enum.md) — The modes in which a sample buffer generator processes a request.
- [`overrideTime`](overridetime.md) — The deadline for sample data and output PTS for the sample buffer.
- [`preferredMinSampleCount`](preferredminsamplecount.md) — The preferred minimum number of samples to load.
- [`startCursor`](startcursor.md) — The starting cursor position.
