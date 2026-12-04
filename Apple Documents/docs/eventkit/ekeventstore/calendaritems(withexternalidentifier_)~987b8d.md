---
title: "calendarItems(withExternalIdentifier:)"
path: /documentation/eventkit/ekeventstore/calendaritems(withexternalidentifier:)
url: https://developer.apple.com/documentation/eventkit/ekeventstore/calendaritems(withexternalidentifier:)
kind: method
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# calendarItems(withExternalIdentifier:)

*Instance Method*

Locates all reminders or the first occurrences of all events with the specified external identifier.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
func calendarItems(withExternalIdentifier externalIdentifier: String) -> [EKCalendarItem]
```

## Parameters

- `externalIdentifier`: The calendar item’s external identifier.

## Return Value

An array of calendar items with the specified identifier.

## Discussion

Use [`calendarItemExternalIdentifier`](../ekcalendaritem/calendaritemexternalidentifier.md) to obtain the external identifier. There may be more than one matching calendar item due to reasons discussed in `calendarItemExternalIdentifier`.

## See Also

### Accessing calendar events

- [`event(withIdentifier:)`](event(withidentifier_)~8e1b36.md) — Locates the first occurrence of an event with a given identifier.
- [`calendarItem(withIdentifier:)`](calendaritem(withidentifier_)~780f12.md) — Locates a reminder or the first occurrence of an event with the specified identifier.
- [`remove(_:span:)`](remove(__span_)~97931a.md) — Removes an event from the event store.
- [`remove(_:span:commit:)`](remove(__span_commit_)~5f15e4.md) — Removes an event or recurring events from the event store by either committing or batching the changes.
- [`remove(_:commit:)`](remove(__commit_)~944647.md) — Removes a reminder from the event store by either committing or batching the changes.
- [`save(_:span:)`](save(__span_)~acad30.md) — Saves changes to an event permanently.
- [`save(_:span:commit:)`](save(__span_commit_)~e5b697.md) — Saves an event or recurring events to the event store by either committing or batching the changes.
- [`save(_:commit:)`](save(__commit_)~cec4a8.md) — Saves changes to a reminder by either committing or batching the changes.
