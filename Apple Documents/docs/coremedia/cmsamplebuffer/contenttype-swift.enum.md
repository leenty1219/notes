---
title: "CMSampleBuffer.ContentType"
path: /documentation/coremedia/cmsamplebuffer/contenttype-swift.enum
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/contenttype-swift.enum
kind: enum
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMSampleBuffer.ContentType

*Enumeration*

Describes the type of content carried by a sample buffer instance.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum ContentType
```

## Topics

### Enumeration Cases

- [`CMSampleBuffer.ContentType.dataBuffer`](contenttype-swift.enum/databuffer.md) — Sample buffer is carrying a block buffer containing bytes.
- [`CMSampleBuffer.ContentType.markerOnly`](contenttype-swift.enum/markeronly.md) — Marker sample buffers have neither data nor format description. These buffers are used for signaling events via the attachments when sample buffer content is not available.
- [`CMSampleBuffer.ContentType.pixelBuffer`](contenttype-swift.enum/pixelbuffer.md) — Sample buffer is carrying a CoreVideo pixel buffer.
- [`CMSampleBuffer.ContentType.sampleReference`](contenttype-swift.enum/samplereference.md) — Sample buffer references sample data at a URL.
- [`CMSampleBuffer.ContentType.taggedBuffers`](contenttype-swift.enum/taggedbuffers.md) — Sample buffer is carrying a group of tagged buffers.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
