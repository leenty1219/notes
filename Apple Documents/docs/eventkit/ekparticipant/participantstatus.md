---
title: "participantStatus"
path: /documentation/eventkit/ekparticipant/participantstatus
url: https://developer.apple.com/documentation/eventkit/ekparticipant/participantstatus
kind: property
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# participantStatus

*Instance Property*

The participant’s attendance status.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var participantStatus: EKParticipantStatus { get }
```

## See Also

### Related Documentation

- [`EKParticipantStatus`](../ekparticipantstatus.md) — The participant’s attendance status for an event.

### Accessing Participant Properties

- [`isCurrentUser`](iscurrentuser.md) — A Boolean value indicating whether this participant represents the owner of this account.
- [`name`](name.md) — The participant’s name.
- [`participantRole`](participantrole.md) — The participant’s role in the event.
- [`participantType`](participanttype.md) — The participant’s type.
- [`url`](url.md) — The URL representing this participant.
- [`contactPredicate`](contactpredicate.md) — A predicate to use with the Contacts framework to retrieve the corresponding contact instance.
