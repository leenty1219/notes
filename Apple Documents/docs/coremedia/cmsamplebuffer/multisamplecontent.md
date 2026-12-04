---
title: "CMSampleBuffer.MultiSampleContent"
path: /documentation/coremedia/cmsamplebuffer/multisamplecontent
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/multisamplecontent
kind: protocol
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMSampleBuffer.MultiSampleContent

*Protocol*

This is a marker protocol to indicate content that supports multiple samples.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol MultiSampleContent : CMSampleBuffer.Content
```

## Relationships

### Inherits From

- [`CMSampleBuffer.Content`](content.md) — All buffer types that can be carried by sample buffer are marked by this protocol.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`CMReadOnlyDataBlockBuffer`](../cmreadonlydatablockbuffer.md) — A block buffer that provides read-only access to the a range of bytes.
- [`CMSampleBuffer.DynamicContent`](dynamiccontent.md) — Sample buffer content not known at compile time.
- [`CMSampleDataReference`](../cmsampledatareference.md) — References sample data in at a URL.
