---
title: "recurrences(of:in:)"
path: /documentation/foundation/calendar/recurrencerule/recurrences(of:in:)-9qfbm
url: https://developer.apple.com/documentation/foundation/calendar/recurrencerule/recurrences(of:in:)-9qfbm
kind: method
module: Foundation
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+"
---

# recurrences(of:in:)

*Instance Method*

Find recurrences of the given date

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+

```swift
func recurrences(of start: Date, in range: PartialRangeThrough<Date>) -> some Sendable & Sequence<Date>

```

## Parameters

- `start`: The date which defines the starting point for the recurrence rule.
- `range`: A range of dates which to search for recurrences.

## Return Value

A sequence of dates conforming to the recurrence rule, in the given `range`. An empty sequence if the rule doesn’t match any dates.

## Discussion

The calculations are implemented according to RFC-5545 and RFC-7529.
