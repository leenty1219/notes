---
title: "endDate"
path: /documentation/eventkit/ekrecurrenceend/enddate
url: https://developer.apple.com/documentation/eventkit/ekrecurrenceend/enddate
kind: property
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# endDate

*Instance Property*

The end date of the recurrence end, or `nil` if the recurrence end is count-based.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var endDate: Date? { get }
```

## See Also

### Accessing Recurrence End Properties

- [`occurrenceCount`](occurrencecount.md) — The occurrence count of the recurrence end, or `0` if the recurrence end is date-based.
