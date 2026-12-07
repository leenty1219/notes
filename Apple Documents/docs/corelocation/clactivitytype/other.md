---
title: "CLActivityType.other"
path: /documentation/corelocation/clactivitytype/other
url: https://developer.apple.com/documentation/corelocation/clactivitytype/other
kind: case
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CLActivityType.other

*Case*

The value that indicates the app is using location manager for an unspecified activity.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case other
```

## Discussion

Use this activity type to describe positioning in activities that aren’t covered by one of the other activity types. This includes activities without a specific user intention, for example, positioning while a user sits on a bench interacting with a device.

## See Also

### Activity types

- [`CLActivityType.airborne`](airborne.md) — The value that indicates activities in the air.
- [`CLActivityType.automotiveNavigation`](automotivenavigation.md) — The value that indicates positioning in an automobile following a road network.
- [`CLActivityType.fitness`](fitness.md) — The value that indicates positioning during dedicated fitness sessions, such as walking workouts, running workouts, cycling workouts, and so on.
- [`CLActivityType.maritime`](maritime.md) — The value that indicates positioning for activities in vessels on water, including while anchored.
- [`CLActivityType.otherNavigation`](othernavigation.md) — The value that indicates positioning for activities that don’t or may not adhere to roads such as cycling, scooters, trains, boats and off-road vehicles.
