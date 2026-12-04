---
title: "creationDate"
path: /documentation/eventkit/ekcalendaritem/creationdate
url: https://developer.apple.com/documentation/eventkit/ekcalendaritem/creationdate
kind: property
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# creationDate

*Instance Property*

The date that this calendar item was created.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var creationDate: Date? { get }
```

## Discussion

If `nil`, this property was not set or was synced in this state.

## See Also

### Accessing Calendar Item Properties

- [`calendar`](calendar.md) — The calendar for the calendar item.
- [`title`](title.md) — The title for the calendar item.
- [`location`](location.md) — The location associated with the calendar item.
- [`lastModifiedDate`](lastmodifieddate.md) — The date that the calendar item was last modified.
- [`timeZone`](timezone.md) — The time zone for the calendar item.
- [`url`](url.md) — The URL for the calendar item.
