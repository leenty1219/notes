---
title: "relativeTime"
path: /documentation/corehaptics/chhapticparametercurve/relativetime
url: https://developer.apple.com/documentation/corehaptics/chhapticparametercurve/relativetime
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# relativeTime

*Instance Property*

The time at which this parameter curve is applied, relative to the start time of the pattern.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
var relativeTime: TimeInterval { get set }
```

## See Also

### Describing the Curve

- [`controlPoints`](controlpoints.md) — An array containing the curve’s control points.
- [`parameterID`](parameterid.md) — The parameter ID defining the type of parameter that the curve represents.
