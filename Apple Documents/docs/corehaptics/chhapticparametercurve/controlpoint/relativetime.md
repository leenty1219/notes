---
title: "relativeTime"
path: /documentation/corehaptics/chhapticparametercurve/controlpoint/relativetime
url: https://developer.apple.com/documentation/corehaptics/chhapticparametercurve/controlpoint/relativetime
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# relativeTime

*Instance Property*

The time at which the associated parameter reaches this value, relative to the start time of the parameter curve.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
var relativeTime: TimeInterval { get set }
```

## Discussion

Think of the time as the control point’s x-coordinate.

## See Also

### Specifying Control Point Coordinates

- [`value`](value.md) — The parameter value of the point.
