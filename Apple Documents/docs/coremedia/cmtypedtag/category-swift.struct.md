---
title: "CMTypedTag.Category"
path: /documentation/coremedia/cmtypedtag/category-swift.struct
url: https://developer.apple.com/documentation/coremedia/cmtypedtag/category-swift.struct
kind: struct
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMTypedTag.Category

*Structure*

An identifier for a media tag category.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct Category
```

## Topics

### Creating Typed Categories

- [`channelID`](category-swift.struct/channelid.md) — A category used for tagging a channel ID.
- [`mediaSubType`](category-swift.struct/mediasubtype.md) — A category used for tagging media subtype metadata.
- [`mediaType`](category-swift.struct/mediatype.md) — A category used for tagging media type metadata.
- [`packingType`](category-swift.struct/packingtype.md) — A category used for tagging frame-packing information.
- [`pixelFormat`](category-swift.struct/pixelformat.md) — A category used for tagging pixel format information.
- [`projectionType`](category-swift.struct/projectiontype.md) — A category used for tagging projection surface information.
- [`stereoView`](category-swift.struct/stereoview.md) — A category used for tagging eye information for 3D video.
- [`stereoViewInterpretation`](category-swift.struct/stereoviewinterpretation.md) — A category used for tagging how to interpret stereo view metadata.
- [`trackID`](category-swift.struct/trackid.md) — A category used for tagging a track ID.
- [`videoLayerID`](category-swift.struct/videolayerid.md) — A category used for tagging a video layer ID.

### Getting Raw Categories

- [`rawCategory`](category-swift.struct/rawcategory.md) — The raw 64-bit representation of the tag’s category.

### Transforming Tag Values

- [`tagValue(for:)`](category-swift.struct/tagvalue(for_)~e4d739.md) — Convert a typed value to a raw tag value for this category.
- [`value(for:)`](category-swift.struct/value(for_)~458305.md) — Convert a tag value into a typed value valid for this category, if possible.

### Initializers

- [`init(rawCategory:valueForTagValue:tagValueForValue:)`](category-swift.struct/init(rawcategory_valuefortagvalue_tagvalueforvalue_)~580f58.md) — Creates a new tag category instance with defined mappings between a raw and typed tag value.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
