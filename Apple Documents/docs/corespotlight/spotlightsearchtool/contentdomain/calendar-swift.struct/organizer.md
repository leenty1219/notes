---
title: "organizer"
path: /documentation/corespotlight/spotlightsearchtool/contentdomain/calendar-swift.struct/organizer
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/contentdomain/calendar-swift.struct/organizer
kind: property
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# organizer

*Instance Property*

Attributes queried for the event organizer/host.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
var organizer: [SearchableItemAttribute]?
```

## See Also

### Getting the domain attributes

- [`attendees`](attendees.md) — Attributes queried for attendees/participants. Default: [`participants`](../../../searchableitemattribute/participants.md)
- [`date`](date.md) — Attributes queried for the event date. Default: [`dueDate`](../../../searchableitemattribute/duedate.md)
- [`location`](location.md) — Attributes queried for the event location. Default: [`namedLocation`](../../../searchableitemattribute/namedlocation.md), [`city`](../../../searchableitemattribute/city.md), [`stateOrProvince`](../../../searchableitemattribute/stateorpro...
