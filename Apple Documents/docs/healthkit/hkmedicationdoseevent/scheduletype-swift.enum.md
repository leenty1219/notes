---
title: "HKMedicationDoseEvent.ScheduleType"
path: /documentation/healthkit/hkmedicationdoseevent/scheduletype-swift.enum
url: https://developer.apple.com/documentation/healthkit/hkmedicationdoseevent/scheduletype-swift.enum
kind: enum
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# HKMedicationDoseEvent.ScheduleType

*Enumeration*

The kind of schedule the system associates with a logged medication dose event.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum ScheduleType
```

## Overview

Each value tells you whether the person logged the dose ad-hoc or in response to a scheduled medication reminder.

## Topics

### Enumeration Cases

- [`HKMedicationDoseEvent.ScheduleType.asNeeded`](scheduletype-swift.enum/asneeded.md) — The person logged this dose event ad-hoc, outside of any scheduled reminder.
- [`HKMedicationDoseEvent.ScheduleType.schedule`](scheduletype-swift.enum/schedule.md) — The person logged this dose event in response to a scheduled medication reminder.

### Initializers

- [`init(rawValue:)`](scheduletype-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
