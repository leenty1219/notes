---
title: "EKParticipantScheduleStatus"
path: /documentation/eventkit/ekparticipantschedulestatus
url: https://developer.apple.com/documentation/eventkit/ekparticipantschedulestatus
kind: enum
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKParticipantScheduleStatus

*Enumeration*

The participant’s scheduled status.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
enum EKParticipantScheduleStatus
```

## Topics

### Constants

- [`EKParticipantScheduleStatus.none`](ekparticipantschedulestatus/none.md) — The invitation hasn’t been sent yet.
- [`EKParticipantScheduleStatus.pending`](ekparticipantschedulestatus/pending.md) — The invitation is in the process of being sent.
- [`EKParticipantScheduleStatus.sent`](ekparticipantschedulestatus/sent.md) — The invitation has been sent, but it’s unclear if it was successfully delivered.
- [`EKParticipantScheduleStatus.delivered`](ekparticipantschedulestatus/delivered.md) — The invitation has been sent and successfully delivered.
- [`EKParticipantScheduleStatus.recipientNotRecognized`](ekparticipantschedulestatus/recipientnotrecognized.md) — The invitation wasn’t delivered because the source doesn’t recognize the recipient.
- [`EKParticipantScheduleStatus.noPrivileges`](ekparticipantschedulestatus/noprivileges.md) — The invitation wasn’t delivered because of insufficient privileges.
- [`EKParticipantScheduleStatus.deliveryFailed`](ekparticipantschedulestatus/deliveryfailed.md) — The invitation wasn’t delivered due to a temporary failure.
- [`EKParticipantScheduleStatus.cannotDeliver`](ekparticipantschedulestatus/cannotdeliver.md) — The invitation wasn’t delivered because the system is unsure of how to deliver it.
- [`EKParticipantScheduleStatus.recipientNotAllowed`](ekparticipantschedulestatus/recipientnotallowed.md) — The invitation wasn’t delivered because scheduling with the participant isn’t allowed.

### Initializers

- [`init(rawValue:)`](ekparticipantschedulestatus/init(rawvalue_)~856649.md)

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
- [`EKParticipantStatus`](ekparticipantstatus.md) — The participant’s attendance status for an event.
