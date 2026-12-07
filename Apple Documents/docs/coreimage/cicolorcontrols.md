---
title: "CIColorControls"
path: /documentation/coreimage/cicolorcontrols
url: https://developer.apple.com/documentation/coreimage/cicolorcontrols
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIColorControls

*Protocol*

The properties you use to configure a color controls filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIColorControls : CIFilterProtocol
```

## Topics

### Instance Properties

- [`brightness`](cicolorcontrols/brightness.md) — The amount of brightness to apply.
- [`contrast`](cicolorcontrols/contrast.md) — The amount of contrast to apply.
- [`inputImage`](cicolorcontrols/inputimage.md) — The image to use as an input image.
- [`saturation`](cicolorcontrols/saturation.md) — The amount of saturation to apply.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`colorControls()`](cifilter-swift.class/colorcontrols().md) — Alters the brightness, contrast, and saturation of an image’s colors.

### Protocols

- [`CIColorAbsoluteDifference`](cicolorabsolutedifference.md)
- [`CIColorClamp`](cicolorclamp.md) — The properties you use to configure a color clamp filter.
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
- [`CISRGBToneCurveToLinear`](cisrgbtonecurvetolinear.md) — The properties you use to configure an sRGB-to-linear filter.
- [`CISystemToneMap`](cisystemtonemap.md) — The protocol for the System Tone Map filter.
- [`CITemperatureAndTint`](citemperatureandtint.md) — The properties you use to configure a temperature and tint filter.
