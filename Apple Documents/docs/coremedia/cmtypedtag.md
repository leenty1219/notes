---
title: "CMTypedTag"
path: /documentation/coremedia/cmtypedtag
url: https://developer.apple.com/documentation/coremedia/cmtypedtag
kind: class
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMTypedTag

*Class*

A tag to set additional metadata on media buffers, with an associated Swift type for its value.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
class CMTypedTag<TypedValue> where TypedValue : Sendable
```

## Topics

### Creating Typed Tags

- [`init(category:value:)`](cmtypedtag/init(category_value_)~ea8ec8.md) — Creates a new instance with the given category and value.

### Inspecting Typed Tags

- [`category`](cmtypedtag/category-swift.property.md) — The category of the tag.
- [`value`](cmtypedtag/value.md) — The value of the tag, represented as its appropriate type.

### Typed Tag Categories

- [`CMTypedTag.Category`](cmtypedtag/category-swift.struct.md) — An identifier for a media tag category.

## Relationships

### Inherits From

- [`CMTag`](cmtag-swift.class.md) — A tag to set additional metadata on media buffers.

### Conforms To

- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Metadata

- [CMMetadata](cmmetadata.md) — The APIs for working with the framework’s Metadata Identifier Services and Metadata Data Type Registry.
- [CMTag](cmtag-api.md) — Types and interfaces for working with Core Media tags.
- [`CMTag`](cmtag-swift.class.md) — A tag to set additional metadata on media buffers.
- [CMTagCollection](cmtagcollection.md) — Objective-C types and interfaces for working with Core Media tag collections.
- [`CMProjectionType`](cmprojectiontype.md) — Constants describing the projection surface information in a 3D video buffer or channel.
- [`CMStereoViewComponents`](cmstereoviewcomponents.md) — Constants describing the stereo views contained within a buffer or channel.
- [`CMStereoViewInterpretationOptions`](cmstereoviewinterpretationoptions.md) — Create a set of stereo view interpretation options from a constant.
- [`CMPackingType`](cmpackingtype.md) — The type of packing within each video frame, if any.
