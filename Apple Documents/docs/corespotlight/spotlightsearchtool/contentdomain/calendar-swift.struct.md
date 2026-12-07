---
title: "SpotlightSearchTool.ContentDomain.Calendar"
path: /documentation/corespotlight/spotlightsearchtool/contentdomain/calendar-swift.struct
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/contentdomain/calendar-swift.struct
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SpotlightSearchTool.ContentDomain.Calendar

*Structure*

Attribute mapping for the calendar domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct Calendar
```

## Topics

### Configuring the domain

- [`init(organizer:attendees:location:date:)`](calendar-swift.struct/init(organizer_attendees_location_date_)~f1559d.md)

### Getting the domain attributes

- [`attendees`](calendar-swift.struct/attendees.md) — Attributes queried for attendees/participants. Default: [`participants`](../../searchableitemattribute/participants.md)
- [`date`](calendar-swift.struct/date.md) — Attributes queried for the event date. Default: [`dueDate`](../../searchableitemattribute/duedate.md)
- [`location`](calendar-swift.struct/location.md) — Attributes queried for the event location. Default: [`namedLocation`](../../searchableitemattribute/namedlocation.md), [`city`](../../searchableitemattribute/city.md), [`stateOrProvince`](../../searchableitemattribute/stateorprovince.md)
- [`organizer`](calendar-swift.struct/organizer.md) — Attributes queried for the event organizer/host.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the calendar domain

- [`calendar`](calendar-swift.type.property.md) — Calendar events, meetings, and scheduled items.
- [`calendar(_:)`](calendar(__)~c7fadb.md) — Calendar events, meetings, and scheduled items with custom attribute mapping.
