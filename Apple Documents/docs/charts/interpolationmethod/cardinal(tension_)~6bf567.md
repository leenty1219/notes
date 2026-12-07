---
title: "cardinal(tension:)"
path: /documentation/charts/interpolationmethod/cardinal(tension:)
url: https://developer.apple.com/documentation/charts/interpolationmethod/cardinal(tension:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# cardinal(tension:)

*Type Method*

Interpolate data points with cardinal spline, using the given tension parameter.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func cardinal(tension: CGFloat) -> InterpolationMethod
```

## Parameters

- `tension`: A parameter that controls the length of tangents in the cardinal spline.
