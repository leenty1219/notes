---
title: "CISmoothLinearGradient"
path: /documentation/coreimage/cismoothlineargradient
url: https://developer.apple.com/documentation/coreimage/cismoothlineargradient
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CISmoothLinearGradient

*Protocol*

The properties you use to configure a smooth linear gradient filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CISmoothLinearGradient : CIFilterProtocol
```

## Topics

### Instance Properties

- [`color0`](cismoothlineargradient/color0.md) — The first color to use in the gradient.
- [`color1`](cismoothlineargradient/color1.md) — The second color to use in the gradient.
- [`point0`](cismoothlineargradient/point0.md) — The starting position of the gradient.
- [`point1`](cismoothlineargradient/point1.md) — The ending position of the gradient.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`smoothLinearGradient()`](cifilter-swift.class/smoothlineargradient().md) — Generates a gradient that blends colors along a linear axis between two defined endpoints.

### Protocols

- [`CIGaussianGradient`](cigaussiangradient.md) — The properties you use to configure a Gaussian gradient filter.
- [`CIHueSaturationValueGradient`](cihuesaturationvaluegradient.md) — The properties you use to configure a hue-saturation-value gradient filter.
- [`CILinearGradient`](cilineargradient.md) — The properties you use to configure a linear gradient filter.
- [`CIRadialGradient`](ciradialgradient.md) — The properties you use to configure a radial gradient filter.
