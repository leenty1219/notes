---
title: "CMPackingType.overUnder"
path: /documentation/coremedia/cmpackingtype/overunder
url: https://developer.apple.com/documentation/coremedia/cmpackingtype/overunder
kind: case
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMPackingType.overUnder

*Case*

The video contains packed frames that have a left eye image on the top and right eye image on the bottom.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
case overUnder
```

## Discussion

For over-under packed frames, the height of a frame in video data is twice as high as the video displayed.

## See Also

### Frame Arrangement

- [`CMPackingType.none`](none.md) — Each frame contains only a single image, and isn’t frame-packed.
- [`CMPackingType.sideBySide`](sidebyside.md) — The video contains packed frames that have a left eye image on the left and right eye image on the right.
