---
title: "CMPackingType"
path: /documentation/coremedia/cmpackingtype
url: https://developer.apple.com/documentation/coremedia/cmpackingtype
kind: enum
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMPackingType

*Enumeration*

The type of packing within each video frame, if any.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
enum CMPackingType
```

## Overview

Frame-packed video contains both the left and right eye images on a single video track. With frame-packed video, use the appropriate Frame Arrangement.

## Topics

### Frame Arrangement

- [`CMPackingType.none`](cmpackingtype/none.md) — Each frame contains only a single image, and isn’t frame-packed.
- [`CMPackingType.sideBySide`](cmpackingtype/sidebyside.md) — The video contains packed frames that have a left eye image on the left and right eye image on the right.
- [`CMPackingType.overUnder`](cmpackingtype/overunder.md) — The video contains packed frames that have a left eye image on the top and right eye image on the bottom.

### Initializers

- [`init(rawValue:)`](cmpackingtype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Metadata

- [CMMetadata](cmmetadata.md) — The APIs for working with the framework’s Metadata Identifier Services and Metadata Data Type Registry.
- [CMTag](cmtag-api.md) — Types and interfaces for working with Core Media tags.
- [`CMTag`](cmtag-swift.class.md) — A tag to set additional metadata on media buffers.
- [`CMTypedTag`](cmtypedtag.md) — A tag to set additional metadata on media buffers, with an associated Swift type for its value.
- [CMTagCollection](cmtagcollection.md) — Objective-C types and interfaces for working with Core Media tag collections.
- [`CMProjectionType`](cmprojectiontype.md) — Constants describing the projection surface information in a 3D video buffer or channel.
- [`CMStereoViewComponents`](cmstereoviewcomponents.md) — Constants describing the stereo views contained within a buffer or channel.
- [`CMStereoViewInterpretationOptions`](cmstereoviewinterpretationoptions.md) — Create a set of stereo view interpretation options from a constant.
