---
title: "CIRadialGradient"
path: /documentation/coreimage/ciradialgradient
url: https://developer.apple.com/documentation/coreimage/ciradialgradient
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIRadialGradient

*Protocol*

The properties you use to configure a radial gradient filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIRadialGradient : CIFilterProtocol
```

## Topics

### Instance Properties

- [`center`](ciradialgradient/center.md) — The center of the effect as x and y coordinates.
- [`color0`](ciradialgradient/color0.md) — The first color to use in the gradient.
- [`color1`](ciradialgradient/color1.md) — The second color to use in the gradient.
- [`radius0`](ciradialgradient/radius0.md) — The radius of the starting circle to use in the gradient.
- [`radius1`](ciradialgradient/radius1.md) — The radius of the ending circle to use in the gradient.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`radialGradient()`](cifilter-swift.class/radialgradient().md) — Generates a gradient that varies radially between two circles having the same center.

### Protocols

- [`CIGaussianGradient`](cigaussiangradient.md) — The properties you use to configure a Gaussian gradient filter.
- [`CIHueSaturationValueGradient`](cihuesaturationvaluegradient.md) — The properties you use to configure a hue-saturation-value gradient filter.
- [`CILinearGradient`](cilineargradient.md) — The properties you use to configure a linear gradient filter.
- [`CISmoothLinearGradient`](cismoothlineargradient.md) — The properties you use to configure a smooth linear gradient filter.
