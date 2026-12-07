---
title: "extent"
path: /documentation/coreimage/ciimageaccumulator/extent
url: https://developer.apple.com/documentation/coreimage/ciimageaccumulator/extent
kind: property
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# extent

*Instance Property*

The extent of the image associated with the image accumulator.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
var extent: CGRect { get }
```

## Discussion

Extent is a rectangle that specifies the size of the image associated with the image accumulator. This rectangle is the size of the complete region of the working coordinate space, and is a fixed area. It specifies the x-value of the rectangle origin, the y-value of the rectangle origin, and the width and height.

## See Also

### Obtaining Data From an Image Accumulator

- [`format`](format.md) — The pixel format of the image accumulator.
- [`image()`](image().md) — Returns the current contents of the image accumulator.
