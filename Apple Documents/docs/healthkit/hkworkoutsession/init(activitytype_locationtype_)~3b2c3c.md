---
title: "init(activityType:locationType:)"
path: /documentation/healthkit/hkworkoutsession/init(activitytype:locationtype:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/init(activitytype:locationtype:)
kind: init
module: HealthKit
platforms: "watchOS 2.0+ (deprecated 3.0)"
---

# init(activityType:locationType:)

*Initializer*

Returns a newly instantiated workout session.

**Availability:** watchOS 2.0+ (deprecated 3.0)

```swift
init(activityType: HKWorkoutActivityType, locationType: HKWorkoutSessionLocationType)
```

## Parameters

- `activityType`: The type of activity being performed in the workout. For a list of possible activities, see [`HKWorkoutActivityType`](../hkworkoutactivitytype.md).
- `locationType`: A value indicating whether the workout was performed indoors or outdoors. For a list of possible location values, see [`HKWorkoutSessionLocationType`](../hkworkoutsessionlocationtype.md).

## Return Value

A newly initialized workout session object for the specified activity type and location.

## Discussion

HealthKit uses the session’s workout activity and location type to fine tune Apple Watch’s sensors for the selected activity. All workout sessions generate higher-frequency heart rate samples; however, an outdoor cycling activity generates more accurate location data, while an indoor cycling activity does not.

## See Also

### Deprecated methods

- [`init(configuration:)`](init(configuration_)~7890ba.md) — Returns a newly instantiated workout session. *(deprecated)*
- [`activityType`](activitytype.md) — The workout activity performed during this session. *(deprecated)*
- [`locationType`](locationtype.md) — A value that indicates whether the workout session occurred indoors or outdoors. *(deprecated)*
