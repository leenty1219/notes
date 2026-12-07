---
title: "isCurrentUser"
path: /documentation/eventkit/ekparticipant/iscurrentuser
url: https://developer.apple.com/documentation/eventkit/ekparticipant/iscurrentuser
kind: property
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 2.0+"
---

# isCurrentUser

*Instance Property*

A Boolean value indicating whether this participant represents the owner of this account.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 2.0+

```swift
var isCurrentUser: Bool { get }
```

## See Also

### Related Documentation

- [Calendar and Reminders Programming Guide](https://developer.apple.com/library/archive/documentation/DataManagement/Conceptual/EventKitProgGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40009765)

### Accessing Participant Properties

- [`name`](name.md) — The participant’s name.
- [`participantRole`](participantrole.md) — The participant’s role in the event.
- [`participantStatus`](participantstatus.md) — The participant’s attendance status.
- [`participantType`](participanttype.md) — The participant’s type.
- [`url`](url.md) — The URL representing this participant.
- [`contactPredicate`](contactpredicate.md) — A predicate to use with the Contacts framework to retrieve the corresponding contact instance.
