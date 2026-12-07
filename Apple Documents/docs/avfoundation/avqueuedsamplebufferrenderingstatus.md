---
title: "AVQueuedSampleBufferRenderingStatus"
path: /documentation/avfoundation/avqueuedsamplebufferrenderingstatus
url: https://developer.apple.com/documentation/avfoundation/avqueuedsamplebufferrenderingstatus
kind: enum
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 10.2+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 1.0+ (deprecated 27.0)"
---

# AVQueuedSampleBufferRenderingStatus

*Enumeration*

The statuses for sample buffer rendering.

**Availability:** iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 10.2+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 1.0+ (deprecated 27.0)

```swift
enum AVQueuedSampleBufferRenderingStatus
```

## Topics

### Status values

- [`AVQueuedSampleBufferRenderingStatus.unknown`](avqueuedsamplebufferrenderingstatus/unknown.md) — The object doesn’t have any sample buffers enqueued. *(deprecated)*
- [`AVQueuedSampleBufferRenderingStatus.rendering`](avqueuedsamplebufferrenderingstatus/rendering.md) — The object is rendering the sample buffer. *(deprecated)*
- [`AVQueuedSampleBufferRenderingStatus.failed`](avqueuedsamplebufferrenderingstatus/failed.md) — The object can no longer render sample buffers because of an error. *(deprecated)*

### Initializers

- [`init(rawValue:)`](avqueuedsamplebufferrenderingstatus/init(rawvalue_)~856649.md) *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Determining rendering status

- [`status`](avsamplebufferaudiorenderer/status.md) — The status of the audio renderer. *(deprecated)*
