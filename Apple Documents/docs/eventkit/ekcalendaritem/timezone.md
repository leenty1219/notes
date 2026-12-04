---
title: "timeZone"
path: /documentation/eventkit/ekcalendaritem/timezone
url: https://developer.apple.com/documentation/eventkit/ekcalendaritem/timezone
kind: property
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# timeZone

*Instance Property*

The time zone for the calendar item.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var timeZone: TimeZone? { get set }
```

## Discussion

If `nil`, the calendar item is a floating event. A floating event is not tied to a particular time zone. It occurs at a given time regardless of the time zone — for example, “lunch at noon.” The start and end times of a floating event should be set as if they were in the system time zone.

## See Also

### Accessing Calendar Item Properties

- [`calendar`](calendar.md) — The calendar for the calendar item.
- [`title`](title.md) — The title for the calendar item.
- [`location`](location.md) — The location associated with the calendar item.
- [`creationDate`](creationdate.md) — The date that this calendar item was created.
- [`lastModifiedDate`](lastmodifieddate.md) — The date that the calendar item was last modified.
- [`url`](url.md) — The URL for the calendar item.
