---
title: "location"
path: /documentation/eventkit/ekcalendaritem/location
url: https://developer.apple.com/documentation/eventkit/ekcalendaritem/location
kind: property
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# location

*Instance Property*

The location associated with the calendar item.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var location: String? { get set }
```

## Discussion

This property is `nil` if the calendar item has no location.

## See Also

### Accessing Calendar Item Properties

- [`calendar`](calendar.md) — The calendar for the calendar item.
- [`title`](title.md) — The title for the calendar item.
- [`creationDate`](creationdate.md) — The date that this calendar item was created.
- [`lastModifiedDate`](lastmodifieddate.md) — The date that the calendar item was last modified.
- [`timeZone`](timezone.md) — The time zone for the calendar item.
- [`url`](url.md) — The URL for the calendar item.
