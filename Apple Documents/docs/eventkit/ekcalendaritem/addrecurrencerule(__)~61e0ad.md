---
title: "addRecurrenceRule(_:)"
path: /documentation/eventkit/ekcalendaritem/addrecurrencerule(_:)
url: https://developer.apple.com/documentation/eventkit/ekcalendaritem/addrecurrencerule(_:)
kind: method
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# addRecurrenceRule(_:)

*Instance Method*

Adds a recurrence rule to the recurrence rule array.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
func addRecurrenceRule(_ rule: EKRecurrenceRule)
```

## Parameters

- `rule`: The rule to be added to [`recurrenceRules`](recurrencerules.md).

## Mentioned in

- [Creating a recurring event](../creating-a-recurring-event.md)
- [Creating events and reminders](../creating-events-and-reminders.md)

## Discussion

The implementation only supports a single recurrence rule. Adding a recurrence rule replaces the single recurrence rule.

## See Also

### Setting Recurrence Rules

- [`hasRecurrenceRules`](hasrecurrencerules.md) — A Boolean value that indicates whether the calendar item has recurrence rules.
- [`removeRecurrenceRule(_:)`](removerecurrencerule(__)~70c50f.md) — Removes a recurrence rule from the recurrence rule array.
- [`recurrenceRules`](recurrencerules.md) — The recurrence rules for the calendar item.
