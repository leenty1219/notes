---
title: "CIHueSaturationValueGradient"
path: /documentation/coreimage/cihuesaturationvaluegradient
url: https://developer.apple.com/documentation/coreimage/cihuesaturationvaluegradient
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIHueSaturationValueGradient

*Protocol*

The properties you use to configure a hue-saturation-value gradient filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIHueSaturationValueGradient : CIFilterProtocol
```

## Topics

### Instance Properties

- [`colorSpace`](cihuesaturationvaluegradient/colorspace.md) — The color space for the generated color wheel.
- [`dither`](cihuesaturationvaluegradient/dither.md) — A Boolean value specifying whether the dither the generated output.
- [`radius`](cihuesaturationvaluegradient/radius.md) — The distance from the center of the effect.
- [`softness`](cihuesaturationvaluegradient/softness.md) — The softness of the generated color wheel.
- [`value`](cihuesaturationvaluegradient/value.md) — The lightness of the hue-saturation gradient.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`hueSaturationValueGradient()`](cifilter-swift.class/huesaturationvaluegradient().md) — Generates a gradient representing a specified color space.

### Protocols

- [`CIGaussianGradient`](cigaussiangradient.md) — The properties you use to configure a Gaussian gradient filter.
- [`CILinearGradient`](cilineargradient.md) — The properties you use to configure a linear gradient filter.
- [`CIRadialGradient`](ciradialgradient.md) — The properties you use to configure a radial gradient filter.
- [`CISmoothLinearGradient`](cismoothlineargradient.md) — The properties you use to configure a smooth linear gradient filter.
