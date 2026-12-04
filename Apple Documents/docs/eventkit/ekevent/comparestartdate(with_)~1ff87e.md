---
title: "compareStartDate(with:)"
path: /documentation/eventkit/ekevent/comparestartdate(with:)
url: https://developer.apple.com/documentation/eventkit/ekevent/comparestartdate(with:)
kind: method
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# compareStartDate(with:)

*Instance Method*

Compares the start date of the receiving event with the start date of another event.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
func compareStartDate(with other: EKEvent) -> ComparisonResult
```

## Parameters

- `other`: The event to compare against.

## Return Value

Returns [`ComparisonResult.orderedAscending`](../../foundation/comparisonresult/orderedascending.md) if the start date of the receiver precedes the start date of `other`. Returns [`ComparisonResult.orderedSame`](../../foundation/comparisonresult/orderedsame.md) if the start dates of the two events are identical. Returns [`ComparisonResult.orderedDescending`](../../foundation/comparisonresult/ordereddescending.md) if the start date of the receiver comes after the start date of `other`.

## Mentioned in

- [Retrieving events and reminders](../retrieving-events-and-reminders.md)

## Discussion

You can pass the selector for this method to the NSArray method [`sortedArray(using:)`](../../foundation/nsarray/sortedarray(using_)-9nhh9~68e22d.md) to create an array of events sorted by start date.
