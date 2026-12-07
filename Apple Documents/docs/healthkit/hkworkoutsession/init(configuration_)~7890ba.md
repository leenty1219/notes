---
title: "init(configuration:)"
path: /documentation/healthkit/hkworkoutsession/init(configuration:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/init(configuration:)
kind: init
module: HealthKit
platforms: "watchOS 3.0+ (deprecated 5.0)"
---

# init(configuration:)

*Initializer*

Returns a newly instantiated workout session.

**Availability:** watchOS 3.0+ (deprecated 5.0)

```swift
init(configuration workoutConfiguration: HKWorkoutConfiguration) throws
```

## Parameters

- `workoutConfiguration`: A workout configuration object containing the configuration data for this workout session.

## Return Value

A newly initialized workout session object, or `nil` if an error occurred.

## Discussion

HealthKit uses the session’s configuration data to fine tune Apple Watch’s sensors for the selected activity. All workout sessions generate higher-frequency heart rate samples; however, an outdoor cycling activity generates more accurate location data, while an indoor cycling activity does not.

## See Also

### Deprecated methods

- [`init(activityType:locationType:)`](init(activitytype_locationtype_)~3b2c3c.md) — Returns a newly instantiated workout session. *(deprecated)*
- [`activityType`](activitytype.md) — The workout activity performed during this session. *(deprecated)*
- [`locationType`](locationtype.md) — A value that indicates whether the workout session occurred indoors or outdoors. *(deprecated)*
