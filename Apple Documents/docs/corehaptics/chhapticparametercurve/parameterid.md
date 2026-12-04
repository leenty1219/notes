---
title: "parameterID"
path: /documentation/corehaptics/chhapticparametercurve/parameterid
url: https://developer.apple.com/documentation/corehaptics/chhapticparametercurve/parameterid
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# parameterID

*Instance Property*

The parameter ID defining the type of parameter that the curve represents.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
var parameterID: CHHapticDynamicParameter.ID { get }
```

## See Also

### Describing the Curve

- [`controlPoints`](controlpoints.md) — An array containing the curve’s control points.
- [`relativeTime`](relativetime.md) — The time at which this parameter curve is applied, relative to the start time of the pattern.
