---
title: "CISRGBToneCurveToLinear"
path: /documentation/coreimage/cisrgbtonecurvetolinear
url: https://developer.apple.com/documentation/coreimage/cisrgbtonecurvetolinear
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CISRGBToneCurveToLinear

*Protocol*

The properties you use to configure an sRGB-to-linear filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CISRGBToneCurveToLinear : CIFilterProtocol
```

## Topics

### Instance Properties

- [`inputImage`](cisrgbtonecurvetolinear/inputimage.md) — The image to use as an input image.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`sRGBToneCurveToLinear()`](cifilter-swift.class/srgbtonecurvetolinear().md) — Converts the colors in an image from sRGB to linear.

### Protocols

- [`CIColorAbsoluteDifference`](cicolorabsolutedifference.md)
- [`CIColorClamp`](cicolorclamp.md) — The properties you use to configure a color clamp filter.
- [`CIColorControls`](cicolorcontrols.md) — The properties you use to configure a color controls filter.
- [`CIColorMatrix`](cicolormatrix.md) — The properties you use to configure a color matrix filter.
- [`CIColorPolynomial`](cicolorpolynomial.md) — The properties you use to configure a color polynomial filter.
- [`CIColorThreshold`](cicolorthreshold.md)
- [`CIColorThresholdOtsu`](cicolorthresholdotsu.md)
- [`CIDepthToDisparity`](cidepthtodisparity.md) — The properties you use to configure a depth-to-disparity filter.
- [`CIDisparityToDepth`](cidisparitytodepth.md) — The properties you use to configure a disparity-to-depth filter.
- [`CIExposureAdjust`](ciexposureadjust.md) — The properties you use to configure an exposure adjust filter.
- [`CIGammaAdjust`](cigammaadjust.md) — The properties you use to configure a gamma adjust filter.
- [`CIHueAdjust`](cihueadjust.md) — The properties you use to configure a hue adjust filter.
- [`CILinearToSRGBToneCurve`](cilineartosrgbtonecurve.md) — The properties you use to configure a linear-to-sRGB filter.
- [`CISystemToneMap`](cisystemtonemap.md) — The protocol for the System Tone Map filter.
- [`CITemperatureAndTint`](citemperatureandtint.md) — The properties you use to configure a temperature and tint filter.
