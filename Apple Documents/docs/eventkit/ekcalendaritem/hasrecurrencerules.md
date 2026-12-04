---
title: "hasRecurrenceRules"
path: /documentation/eventkit/ekcalendaritem/hasrecurrencerules
url: https://developer.apple.com/documentation/eventkit/ekcalendaritem/hasrecurrencerules
kind: property
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# hasRecurrenceRules

*Instance Property*

A Boolean value that indicates whether the calendar item has recurrence rules.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var hasRecurrenceRules: Bool { get }
```

## Discussion

If [`true`](../../swift/true.md), the calendar item has recurrence rules; otherwise it does not.

### Special Considerations

The implementation only supports a single recurrence rule. Adding a recurrence rule replaces the single recurrence rule.

## See Also

### Setting Recurrence Rules

- [`addRecurrenceRule(_:)`](addrecurrencerule(__)~61e0ad.md) — Adds a recurrence rule to the recurrence rule array.
- [`removeRecurrenceRule(_:)`](removerecurrencerule(__)~70c50f.md) — Removes a recurrence rule from the recurrence rule array.
- [`recurrenceRules`](recurrencerules.md) — The recurrence rules for the calendar item.
