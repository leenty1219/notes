---
title: "EKParticipantRole"
path: /documentation/eventkit/ekparticipantrole
url: https://developer.apple.com/documentation/eventkit/ekparticipantrole
kind: enum
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKParticipantRole

*Enumeration*

The participant’s role for an event.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
enum EKParticipantRole
```

## Topics

### Constants

- [`EKParticipantRole.unknown`](ekparticipantrole/unknown.md) — The participant’s role is unknown.
- [`EKParticipantRole.required`](ekparticipantrole/required.md) — The participant’s attendance is required.
- [`EKParticipantRole.optional`](ekparticipantrole/optional.md) — The participant’s attendance is optional.
- [`EKParticipantRole.chair`](ekparticipantrole/chair.md) — The participant is the chair of the event.
- [`EKParticipantRole.nonParticipant`](ekparticipantrole/nonparticipant.md) — The participant does not have an active role in the event.

### Initializers

- [`init(rawValue:)`](ekparticipantrole/init(rawvalue_)~856649.md)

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

- [`EKParticipantType`](ekparticipanttype.md) — The type of participant.
- [`EKParticipantStatus`](ekparticipantstatus.md) — The participant’s attendance status for an event.
- [`EKParticipantScheduleStatus`](ekparticipantschedulestatus.md) — The participant’s scheduled status.
