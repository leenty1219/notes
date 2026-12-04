---
title: "fetchReminders(matching:completion:)"
path: /documentation/eventkit/ekeventstore/fetchreminders(matching:completion:)
url: https://developer.apple.com/documentation/eventkit/ekeventstore/fetchreminders(matching:completion:)
kind: method
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# fetchReminders(matching:completion:)

*Instance Method*

Fetches reminders that match a given predicate.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
func fetchReminders(matching predicate: NSPredicate, completion: @escaping ([EKReminder]?) -> Void) -> Any
```

## Parameters

- `predicate`: A search predicate created with [`predicateForReminders(in:)`](predicateforreminders(in_)~0ae0e6.md).
- `completion`: A closure that receives the reminders that match `predicate`.

## Return Value

A value that represents the asynchronous fetch request. To cancel a fetch request before it completes, pass this value to [`cancelFetchRequest(_:)`](cancelfetchrequest(__)~aa4a1c.md).

## Mentioned in

- [Retrieving events and reminders](../retrieving-events-and-reminders.md)

## Discussion

Only committed reminders are included in the results. To include reminders saved using [`save(_:commit:)`](save(__commit_)~cec4a8.md) with the `commit` parameter set to [`false`](../../swift/false.md), call [`commit()`](commit().md) first.

This method fetches reminders asynchronously.

## See Also

### Searching calendars

- [`enumerateEvents(matching:using:)`](enumerateevents(matching_using_)~baa586.md) — Finds all events that match a given predicate and calls a given callback for each event found.
- [`events(matching:)`](events(matching_)~63bd6a.md) — Finds all events that match a given predicate.
- [`cancelFetchRequest(_:)`](cancelfetchrequest(__)~aa4a1c.md) — Cancels the request to fetch reminders.
- [`predicateForEvents(withStart:end:calendars:)`](predicateforevents(withstart_end_calendars_)~02a69f.md) — Creates a predicate to identify events that occur within a given date range.
- [`predicateForReminders(in:)`](predicateforreminders(in_)~0ae0e6.md) — Creates a predicate to identify all reminders in a collection of calendars.
- [`predicateForCompletedReminders(withCompletionDateStarting:ending:calendars:)`](predicateforcompletedreminders(withcompletiondatestarting_ending_calendars_)~7aaed7.md) — Creates a predicate to identify all completed reminders that occur within a given date range.
- [`predicateForIncompleteReminders(withDueDateStarting:ending:calendars:)`](predicateforincompletereminders(withduedatestarting_ending_calendars_)~297ab7.md) — Creates a predicate to identify all incomplete reminders that occur within a given date range.
- [`EKEventSearchCallback`](../ekeventsearchcallback.md) — The signature for a closure that operates on events when enumerating them.
