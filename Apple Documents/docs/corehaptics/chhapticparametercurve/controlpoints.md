---
title: "controlPoints"
path: /documentation/corehaptics/chhapticparametercurve/controlpoints
url: https://developer.apple.com/documentation/corehaptics/chhapticparametercurve/controlpoints
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# controlPoints

*Instance Property*

An array containing the curve’s control points.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
var controlPoints: [CHHapticParameterCurve.ControlPoint] { get }
```

## See Also

### Describing the Curve

- [`parameterID`](parameterid.md) — The parameter ID defining the type of parameter that the curve represents.
- [`relativeTime`](relativetime.md) — The time at which this parameter curve is applied, relative to the start time of the pattern.
