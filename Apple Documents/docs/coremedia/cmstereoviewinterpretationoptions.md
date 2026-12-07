---
title: "CMStereoViewInterpretationOptions"
path: /documentation/coremedia/cmstereoviewinterpretationoptions
url: https://developer.apple.com/documentation/coremedia/cmstereoviewinterpretationoptions
kind: struct
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMStereoViewInterpretationOptions

*Structure*

Create a set of stereo view interpretation options from a constant.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct CMStereoViewInterpretationOptions
```

## Topics

### Stereo View Options

- [`additionalViews`](cmstereoviewinterpretationoptions/additionalviews.md) — A flag indicating that the video content contains additional views beyond the left or right eye.
- [`stereoOrderReversed`](cmstereoviewinterpretationoptions/stereoorderreversed.md) — Changes the default ordering of eye data, switching it from left-to-right to right-to-left.

### Initializers

- [`init(rawValue:)`](cmstereoviewinterpretationoptions/init(rawvalue_)~856649.md) — Create a new option set with a given value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Metadata

- [CMMetadata](cmmetadata.md) — The APIs for working with the framework’s Metadata Identifier Services and Metadata Data Type Registry.
- [CMTag](cmtag-api.md) — Types and interfaces for working with Core Media tags.
- [`CMTag`](cmtag-swift.class.md) — A tag to set additional metadata on media buffers.
- [`CMTypedTag`](cmtypedtag.md) — A tag to set additional metadata on media buffers, with an associated Swift type for its value.
- [CMTagCollection](cmtagcollection.md) — Objective-C types and interfaces for working with Core Media tag collections.
- [`CMProjectionType`](cmprojectiontype.md) — Constants describing the projection surface information in a 3D video buffer or channel.
- [`CMStereoViewComponents`](cmstereoviewcomponents.md) — Constants describing the stereo views contained within a buffer or channel.
- [`CMPackingType`](cmpackingtype.md) — The type of packing within each video frame, if any.
