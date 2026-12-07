---
title: "locationType"
path: /documentation/healthkit/hkworkoutsession/locationtype
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/locationtype
kind: property
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+ (deprecated 3.0)"
---

# locationType

*Instance Property*

A value that indicates whether the workout session occurred indoors or outdoors.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+ (deprecated 3.0)

```swift
var locationType: HKWorkoutSessionLocationType { get }
```

## Discussion

For a list of possible location values, see [`HKWorkoutSessionLocationType`](../hkworkoutsessionlocationtype.md).

## See Also

### Deprecated methods

- [`init(activityType:locationType:)`](init(activitytype_locationtype_)~3b2c3c.md) — Returns a newly instantiated workout session. *(deprecated)*
- [`init(configuration:)`](init(configuration_)~7890ba.md) — Returns a newly instantiated workout session. *(deprecated)*
- [`activityType`](activitytype.md) — The workout activity performed during this session. *(deprecated)*
