---
title: "attendees"
path: /documentation/corespotlight/spotlightsearchtool/contentdomain/calendar-swift.struct/attendees
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/contentdomain/calendar-swift.struct/attendees
kind: property
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# attendees

*Instance Property*

Attributes queried for attendees/participants. Default: [`participants`](../../../searchableitemattribute/participants.md)

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
var attendees: [SearchableItemAttribute]?
```

## See Also

### Getting the domain attributes

- [`date`](date.md) — Attributes queried for the event date. Default: [`dueDate`](../../../searchableitemattribute/duedate.md)
- [`location`](location.md) — Attributes queried for the event location. Default: [`namedLocation`](../../../searchableitemattribute/namedlocation.md), [`city`](../../../searchableitemattribute/city.md), [`stateOrProvince`](../../../searchableitemattribute/stateorpro...
- [`organizer`](organizer.md) — Attributes queried for the event organizer/host.
