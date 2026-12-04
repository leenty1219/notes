---
title: "EKParticipantStatus"
path: /documentation/eventkit/ekparticipantstatus
url: https://developer.apple.com/documentation/eventkit/ekparticipantstatus
kind: enum
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKParticipantStatus

*Enumeration*

The participant’s attendance status for an event.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
enum EKParticipantStatus
```

## Topics

### Constants

- [`EKParticipantStatus.unknown`](ekparticipantstatus/unknown.md) — The participant’s attendance status is unknown.
- [`EKParticipantStatus.pending`](ekparticipantstatus/pending.md) — The participant has yet to respond to the event.
- [`EKParticipantStatus.accepted`](ekparticipantstatus/accepted.md) — The participant has accepted the event.
- [`EKParticipantStatus.declined`](ekparticipantstatus/declined.md) — The participant has declined the event.
- [`EKParticipantStatus.tentative`](ekparticipantstatus/tentative.md) — The participant’s attendance status is tentative.
- [`EKParticipantStatus.delegated`](ekparticipantstatus/delegated.md) — The participant has delegated attendance to another participant.
- [`EKParticipantStatus.completed`](ekparticipantstatus/completed.md) — The participant’s event has completed.
- [`EKParticipantStatus.inProcess`](ekparticipantstatus/inprocess.md) — The participant’s event is currently in process.

### Initializers

- [`init(rawValue:)`](ekparticipantstatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Defining Participants

- [`EKParticipantRole`](ekparticipantrole.md) — The participant’s role for an event.
- [`EKParticipantType`](ekparticipanttype.md) — The type of participant.
- [`EKParticipantScheduleStatus`](ekparticipantschedulestatus.md) — The participant’s scheduled status.
