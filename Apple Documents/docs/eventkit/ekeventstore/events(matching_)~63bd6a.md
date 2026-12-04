---
title: "events(matching:)"
path: /documentation/eventkit/ekeventstore/events(matching:)
url: https://developer.apple.com/documentation/eventkit/ekeventstore/events(matching:)
kind: method
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# events(matching:)

*Instance Method*

Finds all events that match a given predicate.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
func events(matching predicate: NSPredicate) -> [EKEvent]
```

## Parameters

- `predicate`: A search predicate created with [`predicateForEvents(withStart:end:calendars:)`](predicateforevents(withstart_end_calendars_)~02a69f.md).

## Return Value

An array of events that match `predicate`.

## Mentioned in

- [Retrieving events and reminders](../retrieving-events-and-reminders.md)

## Discussion

Only committed events are included in the results. To include events saved using [`save(_:span:commit:)`](save(__span_commit_)~e5b697.md) with the `commit` parameter set to [`false`](../../swift/false.md), call [`commit()`](commit().md) first.

This method is synchronous. For asynchronous behavior, run the method on another thread with [`dispatch_async`](../../dispatch/dispatch_async.md) or [`Operation`](../../foundation/operation.md).

## See Also

### Searching calendars

- [`enumerateEvents(matching:using:)`](enumerateevents(matching_using_)~baa586.md) — Finds all events that match a given predicate and calls a given callback for each event found.
- [`fetchReminders(matching:completion:)`](fetchreminders(matching_completion_)~d65a47.md) — Fetches reminders that match a given predicate.
- [`cancelFetchRequest(_:)`](cancelfetchrequest(__)~aa4a1c.md) — Cancels the request to fetch reminders.
- [`predicateForEvents(withStart:end:calendars:)`](predicateforevents(withstart_end_calendars_)~02a69f.md) — Creates a predicate to identify events that occur within a given date range.
- [`predicateForReminders(in:)`](predicateforreminders(in_)~0ae0e6.md) — Creates a predicate to identify all reminders in a collection of calendars.
- [`predicateForCompletedReminders(withCompletionDateStarting:ending:calendars:)`](predicateforcompletedreminders(withcompletiondatestarting_ending_calendars_)~7aaed7.md) — Creates a predicate to identify all completed reminders that occur within a given date range.
- [`predicateForIncompleteReminders(withDueDateStarting:ending:calendars:)`](predicateforincompletereminders(withduedatestarting_ending_calendars_)~297ab7.md) — Creates a predicate to identify all incomplete reminders that occur within a given date range.
- [`EKEventSearchCallback`](../ekeventsearchcallback.md) — The signature for a closure that operates on events when enumerating them.
