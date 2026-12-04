---
title: "participantRole"
path: /documentation/eventkit/ekparticipant/participantrole
url: https://developer.apple.com/documentation/eventkit/ekparticipant/participantrole
kind: property
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# participantRole

*Instance Property*

The participant’s role in the event.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var participantRole: EKParticipantRole { get }
```

## See Also

### Related Documentation

- [`EKParticipantRole`](../ekparticipantrole.md) — The participant’s role for an event.

### Accessing Participant Properties

- [`isCurrentUser`](iscurrentuser.md) — A Boolean value indicating whether this participant represents the owner of this account.
- [`name`](name.md) — The participant’s name.
- [`participantStatus`](participantstatus.md) — The participant’s attendance status.
- [`participantType`](participanttype.md) — The participant’s type.
- [`url`](url.md) — The URL representing this participant.
- [`contactPredicate`](contactpredicate.md) — A predicate to use with the Contacts framework to retrieve the corresponding contact instance.
