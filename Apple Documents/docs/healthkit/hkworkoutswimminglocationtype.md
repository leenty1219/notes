---
title: "HKWorkoutSwimmingLocationType"
path: /documentation/healthkit/hkworkoutswimminglocationtype
url: https://developer.apple.com/documentation/healthkit/hkworkoutswimminglocationtype
kind: enum
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+"
---

# HKWorkoutSwimmingLocationType

*Enumeration*

The possible locations for swimming.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+

```swift
enum HKWorkoutSwimmingLocationType
```

## Topics

### Swimming Locations

- [`HKWorkoutSwimmingLocationType.openWater`](hkworkoutswimminglocationtype/openwater.md) — The user swam in open water like a lake or ocean.
- [`HKWorkoutSwimmingLocationType.pool`](hkworkoutswimminglocationtype/pool.md) — The user swam in a pool.
- [`HKWorkoutSwimmingLocationType.unknown`](hkworkoutswimminglocationtype/unknown.md) — The swimming location could not be determined.

### Initializers

- [`init(rawValue:)`](hkworkoutswimminglocationtype/init(rawvalue_)~856649.md)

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
- [`HKWorkoutSessionLocationType`](hkworkoutsessionlocationtype.md) — A constant indicating whether the workout session takes place indoors or outdoors.
- [`swimmingLocationType`](hkworkoutconfiguration/swimminglocationtype.md) — The workout session’s swimming location.
- [`lapLength`](hkworkoutconfiguration/laplength.md) — The length of the lap for a workout session.
