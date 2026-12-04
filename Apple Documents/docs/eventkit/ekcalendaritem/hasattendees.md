---
title: "hasAttendees"
path: /documentation/eventkit/ekcalendaritem/hasattendees
url: https://developer.apple.com/documentation/eventkit/ekcalendaritem/hasattendees
kind: property
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# hasAttendees

*Instance Property*

A Boolean value that indicates whether the calendar item has attendees.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var hasAttendees: Bool { get }
```

## Discussion

If [`true`](../../swift/true.md), the calendar item has attendees; otherwise it does not.

## See Also

### Displaying Attendees

- [`attendees`](attendees.md) — The attendees associated with the calendar item, as an array of [`EKParticipant`](../ekparticipant.md) objects.
