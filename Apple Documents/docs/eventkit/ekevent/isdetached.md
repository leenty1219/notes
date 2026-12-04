---
title: "isDetached"
path: /documentation/eventkit/ekevent/isdetached
url: https://developer.apple.com/documentation/eventkit/ekevent/isdetached
kind: property
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# isDetached

*Instance Property*

A Boolean value that indicates whether an event is a detached instance of a repeating event.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var isDetached: Bool { get }
```

## Discussion

This value is [`true`](../../swift/true.md) if and only if the event is part of a repeating event and one or more of its attributes have been modified from the repeating event’s default attributes.

## See Also

### Accessing Event Properties

- [`eventIdentifier`](eventidentifier.md) — A unique identifier for the event.
- [`availability`](availability.md) — The availability setting for the event.
- [`startDate`](startdate.md) — The start date of the event.
- [`endDate`](enddate.md) — The end date for the event.
- [`isAllDay`](isallday.md) — A Boolean value that indicates whether the event is an all-day event.
- [`occurrenceDate`](occurrencedate.md) — The original occurrence date of an event if it is part of a recurring series.
- [`organizer`](organizer.md) — The organizer associated with the event.
- [`status`](status.md) — The status of the event.
- [`birthdayContactIdentifier`](birthdaycontactidentifier.md) — The contact identifier of the person for this birthday event.
- [`structuredLocation`](structuredlocation.md) — The event’s location with a potential geocoordinate.
- [`birthdayPersonID`](birthdaypersonid.md) — The Address Book framework record identifier of the person for this birthday event. *(deprecated)*
- [`birthdayPersonUniqueID`](birthdaypersonuniqueid.md) — The Address Book framework record identifier of the person for this birthday event. *(deprecated)*
