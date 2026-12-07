---
title: "init(rawCategory:rawTagValue:)"
path: /documentation/coremedia/cmtag-swift.class/init(rawcategory:rawtagvalue:)
url: https://developer.apple.com/documentation/coremedia/cmtag-swift.class/init(rawcategory:rawtagvalue:)
kind: init
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(rawCategory:rawTagValue:)

*Initializer*

Creates a new tag from a category and value.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
init(rawCategory: CMTag.RawCategory, rawTagValue: CMTag.Value)
```

## Parameters

- `rawCategory`: The category of the created tag.
- `rawTagValue`: The value of the created tag.

## Discussion

> **Important**
>
>  To ensure that your tags have a valid category, create new [`CMTag`](../cmtag-swift.class.md) instances with a static method listed in Creating Tags.

## See Also

### Creating Tags

- [`channelID(_:)`](channelid(__)~d5e44c.md) — Creates a new channel ID tag from an integer.
- [`mediaSubType(_:)`](mediasubtype(__)~af8df7.md) — Creates a tag containing media subtype metadata.
- [`mediaType(_:)`](mediatype(__)~f1668d.md) — Creates a tag containing media type metadata.
- [`packingType(_:)`](packingtype(__)~60a6f8.md) — Creates a tag containing frame-packing information.
- [`pixelFormat(_:)`](pixelformat(__)~fffd6e.md) — Creates a tag containing pixel format information.
- [`projectionType(_:)`](projectiontype(__)~bcc95e.md) — Creates a tag containing projection surface information.
- [`stereoView(_:)`](stereoview(__)~66c28e.md) — Creates a tag containing eye information for 3D video.
- [`stereoViewInterpretation(_:)`](stereoviewinterpretation(__)~6758dc.md) — Creates a tag containing information on how to interpret stereo view metadata.
- [`trackID(_:)`](trackid(__)~353f81.md) — Creates a tag containing a track ID.
- [`videoLayerID(_:)`](videolayerid(__)~1c56ff.md) — Creates a tag containing a video layer ID.
