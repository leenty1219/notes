---
title: "recurrenceRules"
path: /documentation/eventkit/ekcalendaritem/recurrencerules
url: https://developer.apple.com/documentation/eventkit/ekcalendaritem/recurrencerules
kind: property
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# recurrenceRules

*Instance Property*

The recurrence rules for the calendar item.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var recurrenceRules: [EKRecurrenceRule]? { get set }
```

## Discussion

The implementation only supports a single recurrence rule.

## See Also

### Setting Recurrence Rules

- [`hasRecurrenceRules`](hasrecurrencerules.md) — A Boolean value that indicates whether the calendar item has recurrence rules.
- [`addRecurrenceRule(_:)`](addrecurrencerule(__)~61e0ad.md) — Adds a recurrence rule to the recurrence rule array.
- [`removeRecurrenceRule(_:)`](removerecurrencerule(__)~70c50f.md) — Removes a recurrence rule from the recurrence rule array.
