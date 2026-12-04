---
title: "CIExposureAdjust"
path: /documentation/coreimage/ciexposureadjust
url: https://developer.apple.com/documentation/coreimage/ciexposureadjust
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIExposureAdjust

*Protocol*

The properties you use to configure an exposure adjust filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIExposureAdjust : CIFilterProtocol
```

## Topics

### Instance Properties

- [`ev`](ciexposureadjust/ev.md) — The amount to adjust the exposure of the image by.
- [`inputImage`](ciexposureadjust/inputimage.md) — The image to use as an input image.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`exposureAdjust()`](cifilter-swift.class/exposureadjust().md) — Adjusts an image’s exposure.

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
- [`CIGammaAdjust`](cigammaadjust.md) — The properties you use to configure a gamma adjust filter.
- [`CIHueAdjust`](cihueadjust.md) — The properties you use to configure a hue adjust filter.
- [`CILinearToSRGBToneCurve`](cilineartosrgbtonecurve.md) — The properties you use to configure a linear-to-sRGB filter.
- [`CISRGBToneCurveToLinear`](cisrgbtonecurvetolinear.md) — The properties you use to configure an sRGB-to-linear filter.
- [`CISystemToneMap`](cisystemtonemap.md) — The protocol for the System Tone Map filter.
- [`CITemperatureAndTint`](citemperatureandtint.md) — The properties you use to configure a temperature and tint filter.
