---
title: "EKParticipantType"
path: /documentation/eventkit/ekparticipanttype
url: https://developer.apple.com/documentation/eventkit/ekparticipanttype
kind: enum
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKParticipantType

*Enumeration*

The type of participant.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
enum EKParticipantType
```

## Topics

### Constants

- [`EKParticipantType.unknown`](ekparticipanttype/unknown.md) — The participant’s type is unknown.
- [`EKParticipantType.person`](ekparticipanttype/person.md) — The participant is a person.
- [`EKParticipantType.room`](ekparticipanttype/room.md) — The participant is a room.
- [`EKParticipantType.resource`](ekparticipanttype/resource.md) — The participant is a resource.
- [`EKParticipantType.group`](ekparticipanttype/group.md) — The participant is a group.

### Initializers

- [`init(rawValue:)`](ekparticipanttype/init(rawvalue_)~856649.md)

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
- [`EKParticipantStatus`](ekparticipantstatus.md) — The participant’s attendance status for an event.
- [`EKParticipantScheduleStatus`](ekparticipantschedulestatus.md) — The participant’s scheduled status.
