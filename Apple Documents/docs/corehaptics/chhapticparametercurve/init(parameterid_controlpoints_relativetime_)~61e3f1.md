---
title: "init(parameterID:controlPoints:relativeTime:)"
path: /documentation/corehaptics/chhapticparametercurve/init(parameterid:controlpoints:relativetime:)
url: https://developer.apple.com/documentation/corehaptics/chhapticparametercurve/init(parameterid:controlpoints:relativetime:)
kind: init
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# init(parameterID:controlPoints:relativeTime:)

*Initializer*

Creates a parameter curve from its parameter ID, control points, and start time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
init(parameterID: CHHapticDynamicParameter.ID, controlPoints: [CHHapticParameterCurve.ControlPoint], relativeTime: TimeInterval)
```

## Parameters

- `parameterID`: The ID indicating the type of the dynamic parameter that the parameter curve is modifying.
- `controlPoints`: An array of control points defining how the parameter curve changes over time.
- `relativeTime`: The time at which to start applying the parameter curve.

## See Also

### Creating a Curve

- [`CHHapticParameterCurve.ControlPoint`](controlpoint.md) — A single control point in a parameter curve.
