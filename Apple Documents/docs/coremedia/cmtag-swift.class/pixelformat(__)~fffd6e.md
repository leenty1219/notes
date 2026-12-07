---
title: "pixelFormat(_:)"
path: /documentation/coremedia/cmtag-swift.class/pixelformat(_:)
url: https://developer.apple.com/documentation/coremedia/cmtag-swift.class/pixelformat(_:)
kind: method
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# pixelFormat(_:)

*Type Method*

Creates a tag containing pixel format information.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static func pixelFormat(_ value: OSType) -> CMTypedTag<OSType>
```

## Parameters

- `value`: The pixel format for this tag. Use a constant from the framework that renders video content. For example, rendering to a [CVPixelBuffer](../../corevideo/cvpixelbuffer-q2e.md) should use a constant from [Pixel Format Identifiers](../../corevideo/pixel-format-identifiers.md).

## Return Value

A new typed tag containing the pixel format represented by `value`.

## See Also

### Creating Tags

- [`channelID(_:)`](channelid(__)~d5e44c.md) — Creates a new channel ID tag from an integer.
- [`mediaSubType(_:)`](mediasubtype(__)~af8df7.md) — Creates a tag containing media subtype metadata.
- [`mediaType(_:)`](mediatype(__)~f1668d.md) — Creates a tag containing media type metadata.
- [`packingType(_:)`](packingtype(__)~60a6f8.md) — Creates a tag containing frame-packing information.
- [`projectionType(_:)`](projectiontype(__)~bcc95e.md) — Creates a tag containing projection surface information.
- [`stereoView(_:)`](stereoview(__)~66c28e.md) — Creates a tag containing eye information for 3D video.
- [`stereoViewInterpretation(_:)`](stereoviewinterpretation(__)~6758dc.md) — Creates a tag containing information on how to interpret stereo view metadata.
- [`trackID(_:)`](trackid(__)~353f81.md) — Creates a tag containing a track ID.
- [`videoLayerID(_:)`](videolayerid(__)~1c56ff.md) — Creates a tag containing a video layer ID.
- [`init(rawCategory:rawTagValue:)`](init(rawcategory_rawtagvalue_)~cbfa19.md) — Creates a new tag from a category and value.
