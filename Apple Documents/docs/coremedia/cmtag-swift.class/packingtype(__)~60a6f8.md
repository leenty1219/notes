---
title: "packingType(_:)"
path: /documentation/coremedia/cmtag-swift.class/packingtype(_:)
url: https://developer.apple.com/documentation/coremedia/cmtag-swift.class/packingtype(_:)
kind: method
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# packingType(_:)

*Type Method*

Creates a tag containing frame-packing information.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static func packingType(_ value: CMPackingType) -> CMTypedTag<CMPackingType>
```

## Parameters

- `value`: The type of frame-packing for this tag.

## Return Value

A new typed tag containing the frame-packing type of `value`.

## See Also

### Creating Tags

- [`channelID(_:)`](channelid(__)~d5e44c.md) — Creates a new channel ID tag from an integer.
- [`mediaSubType(_:)`](mediasubtype(__)~af8df7.md) — Creates a tag containing media subtype metadata.
- [`mediaType(_:)`](mediatype(__)~f1668d.md) — Creates a tag containing media type metadata.
- [`pixelFormat(_:)`](pixelformat(__)~fffd6e.md) — Creates a tag containing pixel format information.
- [`projectionType(_:)`](projectiontype(__)~bcc95e.md) — Creates a tag containing projection surface information.
- [`stereoView(_:)`](stereoview(__)~66c28e.md) — Creates a tag containing eye information for 3D video.
- [`stereoViewInterpretation(_:)`](stereoviewinterpretation(__)~6758dc.md) — Creates a tag containing information on how to interpret stereo view metadata.
- [`trackID(_:)`](trackid(__)~353f81.md) — Creates a tag containing a track ID.
- [`videoLayerID(_:)`](videolayerid(__)~1c56ff.md) — Creates a tag containing a video layer ID.
- [`init(rawCategory:rawTagValue:)`](init(rawcategory_rawtagvalue_)~cbfa19.md) — Creates a new tag from a category and value.
