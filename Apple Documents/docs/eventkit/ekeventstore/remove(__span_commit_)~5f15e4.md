---
title: "remove(_:span:commit:)"
path: /documentation/eventkit/ekeventstore/remove(_:span:commit:)
url: https://developer.apple.com/documentation/eventkit/ekeventstore/remove(_:span:commit:)
kind: method
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+"
---

# remove(_:span:commit:)

*Instance Method*

Removes an event or recurring events from the event store by either committing or batching the changes.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+

```swift
func remove(_ event: EKEvent, span: EKSpan, commit: Bool) throws
```

## Parameters

- `event`: The event to remove.
- `span`: The span that indicates whether to remove a single event or all future instances of the event in the case of a recurring event.
- `commit`: [`true`](../../swift/true.md) to remove the event immediately; otherwise, the change is batched until the [`commit()`](commit().md) method is invoked.

## Mentioned in

- [Creating events and reminders](../creating-events-and-reminders.md)

## Discussion

This method raises an exception if it’s passed an event from another event store.

> **Handling Errors in Swift**
>
>  In Swift, this method returns `Void` and is marked with the `throws` keyword to indicate that it throws an error in cases of failure. Call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Related Documentation

- [`commit()`](commit().md) — Commits all unsaved changes to the event store.

### Accessing calendar events

- [`event(withIdentifier:)`](event(withidentifier_)~8e1b36.md) — Locates the first occurrence of an event with a given identifier.
- [`calendarItem(withIdentifier:)`](calendaritem(withidentifier_)~780f12.md) — Locates a reminder or the first occurrence of an event with the specified identifier.
- [`calendarItems(withExternalIdentifier:)`](calendaritems(withexternalidentifier_)~987b8d.md) — Locates all reminders or the first occurrences of all events with the specified external identifier.
- [`remove(_:span:)`](remove(__span_)~97931a.md) — Removes an event from the event store.
- [`remove(_:commit:)`](remove(__commit_)~944647.md) — Removes a reminder from the event store by either committing or batching the changes.
- [`save(_:span:)`](save(__span_)~acad30.md) — Saves changes to an event permanently.
- [`save(_:span:commit:)`](save(__span_commit_)~e5b697.md) — Saves an event or recurring events to the event store by either committing or batching the changes.
- [`save(_:commit:)`](save(__commit_)~cec4a8.md) — Saves changes to a reminder by either committing or batching the changes.
