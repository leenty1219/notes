---
title: "removeRecurrenceRule(_:)"
path: /documentation/eventkit/ekcalendaritem/removerecurrencerule(_:)
url: https://developer.apple.com/documentation/eventkit/ekcalendaritem/removerecurrencerule(_:)
kind: method
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# removeRecurrenceRule(_:)

*Instance Method*

Removes a recurrence rule from the recurrence rule array.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
func removeRecurrenceRule(_ rule: EKRecurrenceRule)
```

## Parameters

- `rule`: The rule to be removed from [`recurrenceRules`](recurrencerules.md).

## Discussion

The implementation only supports a single recurrence rule.

## See Also

### Setting Recurrence Rules

- [`hasRecurrenceRules`](hasrecurrencerules.md) — A Boolean value that indicates whether the calendar item has recurrence rules.
- [`addRecurrenceRule(_:)`](addrecurrencerule(__)~61e0ad.md) — Adds a recurrence rule to the recurrence rule array.
- [`recurrenceRules`](recurrencerules.md) — The recurrence rules for the calendar item.
