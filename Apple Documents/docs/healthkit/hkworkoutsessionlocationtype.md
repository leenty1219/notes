---
title: "HKWorkoutSessionLocationType"
path: /documentation/healthkit/hkworkoutsessionlocationtype
url: https://developer.apple.com/documentation/healthkit/hkworkoutsessionlocationtype
kind: enum
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKWorkoutSessionLocationType

*Enumeration*

A constant indicating whether the workout session takes place indoors or outdoors.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum HKWorkoutSessionLocationType
```

## Topics

### Constants

- [`HKWorkoutSessionLocationType.unknown`](hkworkoutsessionlocationtype/unknown.md) — It is not known whether the workout session is taking place indoors or outdoors.
- [`HKWorkoutSessionLocationType.indoor`](hkworkoutsessionlocationtype/indoor.md) — The workout session is indoors.
- [`HKWorkoutSessionLocationType.outdoor`](hkworkoutsessionlocationtype/outdoor.md) — The workout session is outdoors.

### Initializers

- [`init(rawValue:)`](hkworkoutsessionlocationtype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Session settings

- [`activityType`](hkworkoutconfiguration/activitytype.md) — The workout session’s activity type.
- [`locationType`](hkworkoutconfiguration/locationtype.md) — The workout session’s location.
- [`swimmingLocationType`](hkworkoutconfiguration/swimminglocationtype.md) — The workout session’s swimming location.
- [`HKWorkoutSwimmingLocationType`](hkworkoutswimminglocationtype.md) — The possible locations for swimming.
- [`lapLength`](hkworkoutconfiguration/laplength.md) — The length of the lap for a workout session.
