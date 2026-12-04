---
title: "activityType"
path: /documentation/healthkit/hkworkoutsession/activitytype
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/activitytype
kind: property
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+ (deprecated 3.0)"
---

# activityType

*Instance Property*

The workout activity performed during this session.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+ (deprecated 3.0)

```swift
var activityType: HKWorkoutActivityType { get }
```

## Discussion

For a list of possible activity types, see [`HKWorkoutActivityType`](../hkworkoutactivitytype.md).

## See Also

### Deprecated methods

- [`init(activityType:locationType:)`](init(activitytype_locationtype_)~3b2c3c.md) — Returns a newly instantiated workout session. *(deprecated)*
- [`init(configuration:)`](init(configuration_)~7890ba.md) — Returns a newly instantiated workout session. *(deprecated)*
- [`locationType`](locationtype.md) — A value that indicates whether the workout session occurred indoors or outdoors. *(deprecated)*
