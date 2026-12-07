---
title: "CMSampleBuffer.DynamicContent"
path: /documentation/coremedia/cmsamplebuffer/dynamiccontent
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/dynamiccontent
kind: enum
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMSampleBuffer.DynamicContent

*Enumeration*

Sample buffer content not known at compile time.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum DynamicContent
```

## Topics

### Enumeration Cases

- [`CMSampleBuffer.DynamicContent.dataBuffer(_:)`](dynamiccontent/databuffer(__)~cddd03.md)
- [`CMSampleBuffer.DynamicContent.markerOnly`](dynamiccontent/markeronly.md)
- [`CMSampleBuffer.DynamicContent.pixelBuffer(_:)`](dynamiccontent/pixelbuffer(__)~b2bb34.md)
- [`CMSampleBuffer.DynamicContent.sampleReference(_:)`](dynamiccontent/samplereference(__)~0b932f.md)
- [`CMSampleBuffer.DynamicContent.taggedBuffers(_:)`](dynamiccontent/taggedbuffers(__)~69a131.md)

## Relationships

### Conforms To

- [`CMSampleBuffer.Content`](content.md) — All buffer types that can be carried by sample buffer are marked by this protocol.
- [`CMSampleBuffer.MultiSampleContent`](multisamplecontent.md) — This is a marker protocol to indicate content that supports multiple samples.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
