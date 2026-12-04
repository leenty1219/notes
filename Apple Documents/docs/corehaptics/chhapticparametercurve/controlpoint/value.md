---
title: "value"
path: /documentation/corehaptics/chhapticparametercurve/controlpoint/value
url: https://developer.apple.com/documentation/corehaptics/chhapticparametercurve/controlpoint/value
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# value

*Instance Property*

The parameter value of the point.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
var value: Float { get set }
```

## Discussion

Think of the value as the control point’s y-coordinate.

> **Note**
>
>  The range of possible values varies between different parameters.

## See Also

### Specifying Control Point Coordinates

- [`relativeTime`](relativetime.md) — The time at which the associated parameter reaches this value, relative to the start time of the parameter curve.
