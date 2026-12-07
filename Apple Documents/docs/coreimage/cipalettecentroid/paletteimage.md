---
title: "paletteImage"
path: /documentation/coreimage/cipalettecentroid/paletteimage
url: https://developer.apple.com/documentation/coreimage/cipalettecentroid/paletteimage
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# paletteImage

*Instance Property*

The input color palette, obtained by using a k-means clustering filter.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
var paletteImage: CIImage? { get set }
```

## See Also

### Instance Properties

- [`inputImage`](inputimage.md) — The image to use as an input image.
- [`perceptual`](perceptual.md) — A Boolean value that specifies whether the filter applies the color palette in a perceptual color space.
