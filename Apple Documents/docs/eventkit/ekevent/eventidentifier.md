---
title: "eventIdentifier"
path: /documentation/eventkit/ekevent/eventidentifier
url: https://developer.apple.com/documentation/eventkit/ekevent/eventidentifier
kind: property
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# eventIdentifier

*Instance Property*

A unique identifier for the event.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var eventIdentifier: String! { get }
```

## Mentioned in

- [Retrieving events and reminders](../retrieving-events-and-reminders.md)

## Discussion

You can use this identifier to look up an event with the EKEventStore method [`event(withIdentifier:)`](../ekeventstore/event(withidentifier_)~8e1b36.md).

If the calendar of an event changes, its identifier most likely changes as well.

## See Also

### Accessing Event Properties

- [`availability`](availability.md) — The availability setting for the event.
- [`startDate`](startdate.md) — The start date of the event.
- [`endDate`](enddate.md) — The end date for the event.
- [`isAllDay`](isallday.md) — A Boolean value that indicates whether the event is an all-day event.
- [`occurrenceDate`](occurrencedate.md) — The original occurrence date of an event if it is part of a recurring series.
- [`isDetached`](isdetached.md) — A Boolean value that indicates whether an event is a detached instance of a repeating event.
- [`organizer`](organizer.md) — The organizer associated with the event.
- [`status`](status.md) — The status of the event.
- [`birthdayContactIdentifier`](birthdaycontactidentifier.md) — The contact identifier of the person for this birthday event.
- [`structuredLocation`](structuredlocation.md) — The event’s location with a potential geocoordinate.
- [`birthdayPersonID`](birthdaypersonid.md) — The Address Book framework record identifier of the person for this birthday event. *(deprecated)*
- [`birthdayPersonUniqueID`](birthdaypersonuniqueid.md) — The Address Book framework record identifier of the person for this birthday event. *(deprecated)*
