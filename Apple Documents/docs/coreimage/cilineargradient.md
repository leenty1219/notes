---
title: "CILinearGradient"
path: /documentation/coreimage/cilineargradient
url: https://developer.apple.com/documentation/coreimage/cilineargradient
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CILinearGradient

*Protocol*

The properties you use to configure a linear gradient filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CILinearGradient : CIFilterProtocol
```

## Topics

### Instance Properties

- [`color0`](cilineargradient/color0.md) — The first color to use in the gradient.
- [`color1`](cilineargradient/color1.md) — The second color to use in the gradient.
- [`point0`](cilineargradient/point0.md) — The starting position of the gradient.
- [`point1`](cilineargradient/point1.md) — The ending position of the gradient.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`linearGradient()`](cifilter-swift.class/lineargradient().md) — Generates a color gradient that varies along a linear axis between two defined endpoints.

### Protocols

- [`CIGaussianGradient`](cigaussiangradient.md) — The properties you use to configure a Gaussian gradient filter.
- [`CIHueSaturationValueGradient`](cihuesaturationvaluegradient.md) — The properties you use to configure a hue-saturation-value gradient filter.
- [`CIRadialGradient`](ciradialgradient.md) — The properties you use to configure a radial gradient filter.
- [`CISmoothLinearGradient`](cismoothlineargradient.md) — The properties you use to configure a smooth linear gradient filter.
