---
title: "intensity"
path: /documentation/coreimage/cicolormonochrome/intensity
url: https://developer.apple.com/documentation/coreimage/cicolormonochrome/intensity
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# intensity

*Instance Property*

The intensity of the monochrome effect.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var intensity: Float { get set }
```

## Discussion

A value of 1.0 creates a monochrome image using the supplied color. A value of 0.0 has no effect on the image.

## See Also

### Instance Properties

- [`color`](color.md) — The monochrome color to apply to the image.
- [`inputImage`](inputimage.md) — The image to use as an input image.
