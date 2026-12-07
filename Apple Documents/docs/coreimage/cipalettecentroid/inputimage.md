---
title: "inputImage"
path: /documentation/coreimage/cipalettecentroid/inputimage
url: https://developer.apple.com/documentation/coreimage/cipalettecentroid/inputimage
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# inputImage

*Instance Property*

The image to use as an input image.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
var inputImage: CIImage? { get set }
```

## See Also

### Instance Properties

- [`paletteImage`](paletteimage.md) — The input color palette, obtained by using a k-means clustering filter.
- [`perceptual`](perceptual.md) — A Boolean value that specifies whether the filter applies the color palette in a perceptual color space.
