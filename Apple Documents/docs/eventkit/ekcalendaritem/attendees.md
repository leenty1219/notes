---
title: "attendees"
path: /documentation/eventkit/ekcalendaritem/attendees
url: https://developer.apple.com/documentation/eventkit/ekcalendaritem/attendees
kind: property
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# attendees

*Instance Property*

The attendees associated with the calendar item, as an array of [`EKParticipant`](../ekparticipant.md) objects.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var attendees: [EKParticipant]? { get }
```

## Discussion

This property is read-only; it is not possible to add attendees with Event Kit. This property is `nil` if the calendar item has no attendees.

## See Also

### Displaying Attendees

- [`hasAttendees`](hasattendees.md) — A Boolean value that indicates whether the calendar item has attendees.
