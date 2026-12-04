---
title: "CMSampleDataReference"
path: /documentation/coremedia/cmsampledatareference
url: https://developer.apple.com/documentation/coremedia/cmsampledatareference
kind: struct
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMSampleDataReference

*Structure*

References sample data in at a URL.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct CMSampleDataReference
```

## Overview

The size of the data is provided as [`totalSampleSize`](cmreadysamplebuffer/totalsamplesize.md).

## Topics

### Initializers

- [`init(containerLocation:byteOffset:)`](cmsampledatareference/init(containerlocation_byteoffset_)~b9eedc.md)

### Instance Properties

- [`byteOffset`](cmsampledatareference/byteoffset.md) — Offset of the sample data in the container.
- [`containerLocation`](cmsampledatareference/containerlocation.md) — Container of the sample data.

## Relationships

### Conforms To

- [`CMSampleBuffer.Content`](cmsamplebuffer/content.md) — All buffer types that can be carried by sample buffer are marked by this protocol.
- [`CMSampleBuffer.ContentWithFormatDescription`](cmsamplebuffer/contentwithformatdescription.md) — This is a marker protocol to indicate content that always has a format description.
- [`CMSampleBuffer.MultiSampleContent`](cmsamplebuffer/multisamplecontent.md) — This is a marker protocol to indicate content that supports multiple samples.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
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
- [`CMTaggedDynamicBuffer`](cmtaggeddynamicbuffer.md) — Contains a collection of tags associated with a read-only media buffer.
