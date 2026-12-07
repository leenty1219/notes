---
title: "CMTaggedDynamicBuffer"
path: /documentation/coremedia/cmtaggeddynamicbuffer
url: https://developer.apple.com/documentation/coremedia/cmtaggeddynamicbuffer
kind: struct
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMTaggedDynamicBuffer

*Structure*

Contains a collection of tags associated with a read-only media buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct CMTaggedDynamicBuffer
```

## Topics

### Initializers

- [`init(tags:content:)`](cmtaggeddynamicbuffer/init(tags_content_)-1hscu~95bd31.md)
- [`init(tags:content:)`](cmtaggeddynamicbuffer/init(tags_content_)-1ttie~3c0f06.md)
- [`init(tags:content:)`](cmtaggeddynamicbuffer/init(tags_content_)-5jtjt~bf77a2.md)
- [`init(tags:content:)`](cmtaggeddynamicbuffer/init(tags_content_)-5xcim~508285.md)
- [`init(unsafeBuffer:)`](cmtaggeddynamicbuffer/init(unsafebuffer_)~32025e.md)

### Instance Properties

- [`content`](cmtaggeddynamicbuffer/content-swift.property.md) — Buffer containing media.
- [`tags`](cmtaggeddynamicbuffer/tags.md) — Tags associated with the content.

### Instance Methods

- [`withUnsafeTaggedBuffer(_:)`](cmtaggeddynamicbuffer/withunsafetaggedbuffer(__)~06f037.md)

### Enumerations

- [`CMTaggedDynamicBuffer.Content`](cmtaggeddynamicbuffer/content-swift.enum.md) — A read-only buffer associated with the tags.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Sample Processing

- [CMSampleBuffer](cmsamplebuffer-api.md) — An object that contains zero or more media samples of a uniform media type.
- [CMBlockBuffer](cmblockbuffer-api.md) — An object the system uses to move blocks of memory through a processing system.
- [CMTaggedBufferGroup](cmtaggedbuffergroup.md) — Objective-C types and interfaces for working with Core Media tagged buffer groups.
- [CMFormatDescription](cmformatdescription-api.md) — A media format descriptor that describes the samples in a sample buffer.
- [CMAttachment](cmattachment-api.md) — Add supporting metadata to sample buffers.
- [`CMTaggedBuffer`](cmtaggedbuffer.md) — An instance of a media buffer containing metadata tags.
- [`CMMutableDataBlockBuffer`](cmmutabledatablockbuffer.md) — A block buffer that provides read-write access to a range of bytes.
- [`CMReadOnlyDataBlockBuffer`](cmreadonlydatablockbuffer.md) — A block buffer that provides read-only access to the a range of bytes.
- [`CMReadySampleBuffer`](cmreadysamplebuffer.md) — Buffer carrying readily available samples of media data.
- [`CMSampleDataReference`](cmsampledatareference.md) — References sample data in at a URL.
