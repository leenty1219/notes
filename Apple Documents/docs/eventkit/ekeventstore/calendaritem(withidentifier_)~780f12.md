---
title: "calendarItem(withIdentifier:)"
path: /documentation/eventkit/ekeventstore/calendaritem(withidentifier:)
url: https://developer.apple.com/documentation/eventkit/ekeventstore/calendaritem(withidentifier:)
kind: method
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# calendarItem(withIdentifier:)

*Instance Method*

Locates a reminder or the first occurrence of an event with the specified identifier.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
func calendarItem(withIdentifier identifier: String) -> EKCalendarItem?
```

## Parameters

- `identifier`: The calendar item’s unique identifier.

## Return Value

The reminder or the first occurrence of an event with the specified identifier, or `nil` if neither is found.

## Mentioned in

- [Retrieving events and reminders](../retrieving-events-and-reminders.md)

## See Also

### Accessing calendar events

- [`event(withIdentifier:)`](event(withidentifier_)~8e1b36.md) — Locates the first occurrence of an event with a given identifier.
- [`calendarItems(withExternalIdentifier:)`](calendaritems(withexternalidentifier_)~987b8d.md) — Locates all reminders or the first occurrences of all events with the specified external identifier.
- [`remove(_:span:)`](remove(__span_)~97931a.md) — Removes an event from the event store.
- [`remove(_:span:commit:)`](remove(__span_commit_)~5f15e4.md) — Removes an event or recurring events from the event store by either committing or batching the changes.
- [`remove(_:commit:)`](remove(__commit_)~944647.md) — Removes a reminder from the event store by either committing or batching the changes.
- [`save(_:span:)`](save(__span_)~acad30.md) — Saves changes to an event permanently.
- [`save(_:span:commit:)`](save(__span_commit_)~e5b697.md) — Saves an event or recurring events to the event store by either committing or batching the changes.
- [`save(_:commit:)`](save(__commit_)~cec4a8.md) — Saves changes to a reminder by either committing or batching the changes.
