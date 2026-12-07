---
title: "recurrences(of:in:)"
path: /documentation/foundation/calendar/recurrencerule/recurrences(of:in:)-4y30t
url: https://developer.apple.com/documentation/foundation/calendar/recurrencerule/recurrences(of:in:)-4y30t
kind: method
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# recurrences(of:in:)

*Instance Method*

Find recurrences of the given date

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
func recurrences(of start: Date, in range: Range<Date>? = nil) -> some Sendable & Sequence<Date>

```

## Parameters

- `start`: The date which defines the starting point for the recurrence rule.
- `range`: A range of dates which to search for recurrences. If `nil`, return all recurrences of the event.

## Return Value

A sequence of dates conforming to the recurrence rule, in the given `range`. An empty sequence if the rule doesn’t match any dates.

## Discussion

The calculations are implemented according to RFC-5545 and RFC-7529.
