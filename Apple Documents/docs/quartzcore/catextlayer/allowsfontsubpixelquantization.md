---
title: "allowsFontSubpixelQuantization"
path: /documentation/quartzcore/catextlayer/allowsfontsubpixelquantization
url: https://developer.apple.com/documentation/quartzcore/catextlayer/allowsfontsubpixelquantization
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# allowsFontSubpixelQuantization

*Instance Property*

Determines whether to allow subpixel quantization for the graphics context used for text rendering.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var allowsFontSubpixelQuantization: Bool { get set }
```

## Discussion

When enabled, the graphics context used for text rendering may quantize the subpixel positions of glyphs.

## See Also

### Text Visual Properties

- [`font`](font.md) — The font used to render the receiver’s text.
- [`fontSize`](fontsize.md) — The font size used to render the receiver’s text. Animatable.
- [`foregroundColor`](foregroundcolor.md) — The color used to render the receiver’s text. Animatable.
