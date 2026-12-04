---
title: "HKMedicationDoseEvent.LogStatus"
path: /documentation/healthkit/hkmedicationdoseevent/logstatus-swift.enum
url: https://developer.apple.com/documentation/healthkit/hkmedicationdoseevent/logstatus-swift.enum
kind: enum
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# HKMedicationDoseEvent.LogStatus

*Enumeration*

The statuses the system assigns to a logged medication dose event.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum LogStatus
```

## Topics

### Enumeration Cases

- [`HKMedicationDoseEvent.LogStatus.notInteracted`](logstatus-swift.enum/notinteracted.md) — The person doesn’t interact with a scheduled medication reminder.
- [`HKMedicationDoseEvent.LogStatus.notLogged`](logstatus-swift.enum/notlogged.md) — The person undoes a previously logged medication status.
- [`HKMedicationDoseEvent.LogStatus.notificationNotSent`](logstatus-swift.enum/notificationnotsent.md) — The system assigns this status when it fails to deliver a scheduled medication notification.
- [`HKMedicationDoseEvent.LogStatus.skipped`](logstatus-swift.enum/skipped.md) — The person logs that they skipped the medication dose.
- [`HKMedicationDoseEvent.LogStatus.snoozed`](logstatus-swift.enum/snoozed.md) — The person snoozes a scheduled medication notification.
- [`HKMedicationDoseEvent.LogStatus.taken`](logstatus-swift.enum/taken.md) — The person logs that they took the medication dose.

### Initializers

- [`init(rawValue:)`](logstatus-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
