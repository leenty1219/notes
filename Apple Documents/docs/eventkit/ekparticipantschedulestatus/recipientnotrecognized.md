---
title: "EKParticipantScheduleStatus.recipientNotRecognized"
path: /documentation/eventkit/ekparticipantschedulestatus/recipientnotrecognized
url: https://developer.apple.com/documentation/eventkit/ekparticipantschedulestatus/recipientnotrecognized
kind: case
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKParticipantScheduleStatus.recipientNotRecognized

*Case*

The invitation wasn’t delivered because the source doesn’t recognize the recipient.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
case recipientNotRecognized
```

## See Also

### Constants

- [`EKParticipantScheduleStatus.none`](none.md) — The invitation hasn’t been sent yet.
- [`EKParticipantScheduleStatus.pending`](pending.md) — The invitation is in the process of being sent.
- [`EKParticipantScheduleStatus.sent`](sent.md) — The invitation has been sent, but it’s unclear if it was successfully delivered.
- [`EKParticipantScheduleStatus.delivered`](delivered.md) — The invitation has been sent and successfully delivered.
- [`EKParticipantScheduleStatus.noPrivileges`](noprivileges.md) — The invitation wasn’t delivered because of insufficient privileges.
- [`EKParticipantScheduleStatus.deliveryFailed`](deliveryfailed.md) — The invitation wasn’t delivered due to a temporary failure.
- [`EKParticipantScheduleStatus.cannotDeliver`](cannotdeliver.md) — The invitation wasn’t delivered because the system is unsure of how to deliver it.
- [`EKParticipantScheduleStatus.recipientNotAllowed`](recipientnotallowed.md) — The invitation wasn’t delivered because scheduling with the participant isn’t allowed.
