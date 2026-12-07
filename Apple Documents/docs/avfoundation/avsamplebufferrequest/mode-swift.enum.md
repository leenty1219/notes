---
title: "AVSampleBufferRequest.Mode"
path: /documentation/avfoundation/avsamplebufferrequest/mode-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrequest/mode-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVSampleBufferRequest.Mode

*Enumeration*

The modes in which a sample buffer generator processes a request.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum Mode
```

## Topics

### Mode scheduling

- [`AVSampleBufferRequest.Mode.immediate`](mode-swift.enum/immediate.md) — A mode that indicates that sample buffer creation requests load data as soon as possible.
- [`AVSampleBufferRequest.Mode.scheduled`](mode-swift.enum/scheduled.md) — A mode that indicates that sample buffer creation requests load data according to a scheduled deadline.
- [`AVSampleBufferRequest.Mode.opportunistic`](mode-swift.enum/opportunistic.md) — A mode that indicates that opportunistic sample buffer creation requests load data as soon as possible.

### Initializers

- [`init(rawValue:)`](mode-swift.enum/init(rawvalue_)~856649.md)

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
- [`AVSampleBufferRequest.Direction`](direction-swift.enum.md) — The modes that describe the buffer request direction.
- [`limitCursor`](limitcursor.md) — The limiting position for sample loading.
- [`maxSampleCount`](maxsamplecount.md) — The maximum number of samples to load.
- [`mode`](mode-swift.property.md) — The sample buffer request mode.
- [`overrideTime`](overridetime.md) — The deadline for sample data and output PTS for the sample buffer.
- [`preferredMinSampleCount`](preferredminsamplecount.md) — The preferred minimum number of samples to load.
- [`startCursor`](startcursor.md) — The starting cursor position.
