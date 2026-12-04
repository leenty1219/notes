---
title: "removeCalendar(_:commit:)"
path: /documentation/eventkit/ekeventstore/removecalendar(_:commit:)
url: https://developer.apple.com/documentation/eventkit/ekeventstore/removecalendar(_:commit:)
kind: method
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+"
---

# removeCalendar(_:commit:)

*Instance Method*

Removes a calendar from the event store by either committing or batching the changes.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+

```swift
func removeCalendar(_ calendar: EKCalendar, commit: Bool) throws
```

## Parameters

- `calendar`: The calendar to remove.
- `commit`: [`true`](../../swift/true.md) to remove the calendar immediately; otherwise, the change is batched until the [`commit()`](commit().md) method is invoked.

## Discussion

This method raises an exception if `calendar` belongs to another event store.

> **Handling Errors in Swift**
>
>  In Swift, this method returns `Void` and is marked with the `throws` keyword to indicate that it throws an error in cases of failure. Call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Accessing calendars

- [`defaultCalendarForNewEvents`](defaultcalendarfornewevents.md) — The calendar that events are added to by default, as specified by user settings.
- [`defaultCalendarForNewReminders()`](defaultcalendarfornewreminders().md) — Identifies the default calendar for adding reminders to, as specified by user settings.
- [`calendars(for:)`](calendars(for_)~9c736f.md) — Identifies the calendars that support a given entity type, such as reminders or events.
- [`calendar(withIdentifier:)`](calendar(withidentifier_)~a8e16e.md) — Locates a calendar with the specified identifier.
- [`saveCalendar(_:commit:)`](savecalendar(__commit_)~7ba42d.md) — Saves a calendar to the event store by either committing or batching the changes.
- [`calendars`](calendars.md) — The calendars associated with the event store. *(deprecated)*
