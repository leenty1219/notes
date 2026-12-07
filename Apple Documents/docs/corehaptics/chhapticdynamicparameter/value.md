---
title: "value"
path: /documentation/corehaptics/chhapticdynamicparameter/value
url: https://developer.apple.com/documentation/corehaptics/chhapticdynamicparameter/value
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# value

*Instance Property*

The value of the dynamic parameter.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
var value: Float { get set }
```

## Discussion

The range of possible values varies between different parameters. For example, the dynamic parameter for haptic intensity ranges from 0 and 1, indicating a multiplicative envelope, whereas the dynamic parameter for haptic sharpness varies between -1 and 1, indicating that the parameter can additively increase or decrease the sharpness.

## See Also

### Specifying a Dynamic Parameter’s Value

- [`parameterID`](parameterid.md) — The dynamic parameter ID defining the type of parameter being modified.
- [`relativeTime`](relativetime.md) — The time at which this dynamic parameter is applied, relative to the start time of the pattern.
