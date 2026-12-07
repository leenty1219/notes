---
title: "EKAlarmProximity"
path: /documentation/eventkit/ekalarmproximity
url: https://developer.apple.com/documentation/eventkit/ekalarmproximity
kind: enum
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKAlarmProximity

*Enumeration*

A value indicating whether an alarm is triggered by entering or exiting a region.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
enum EKAlarmProximity
```

## Topics

### Constants

- [`EKAlarmProximity.none`](ekalarmproximity/none.md) — The alarm has no proximity trigger.
- [`EKAlarmProximity.enter`](ekalarmproximity/enter.md) — The alarm is set to fire when entering a region.
- [`EKAlarmProximity.leave`](ekalarmproximity/leave.md) — The alarm is set to fire when leaving a region.

### Initializers

- [`init(rawValue:)`](ekalarmproximity/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Setting GeoFence-based Alarms

- [`proximity`](ekalarm/proximity.md) — A value indicating how a location-based alarm is triggered.
- [`structuredLocation`](ekalarm/structuredlocation.md) — The location to trigger an alarm.
