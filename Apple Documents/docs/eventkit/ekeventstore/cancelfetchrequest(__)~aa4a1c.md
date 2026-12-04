---
title: "cancelFetchRequest(_:)"
path: /documentation/eventkit/ekeventstore/cancelfetchrequest(_:)
url: https://developer.apple.com/documentation/eventkit/ekeventstore/cancelfetchrequest(_:)
kind: method
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# cancelFetchRequest(_:)

*Instance Method*

Cancels the request to fetch reminders.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
func cancelFetchRequest(_ fetchIdentifier: Any)
```

## Parameters

- `fetchIdentifier`: The identifier of the request as returned by [`fetchReminders(matching:completion:)`](fetchreminders(matching_completion_)~d65a47.md).

## Mentioned in

- [Retrieving events and reminders](../retrieving-events-and-reminders.md)

## Discussion

After canceling a fetch request, EventKit doesn’t call the completion originally specified in [`fetchReminders(matching:completion:)`](fetchreminders(matching_completion_)~d65a47.md).

## See Also

### Searching calendars

- [`enumerateEvents(matching:using:)`](enumerateevents(matching_using_)~baa586.md) — Finds all events that match a given predicate and calls a given callback for each event found.
- [`events(matching:)`](events(matching_)~63bd6a.md) — Finds all events that match a given predicate.
- [`fetchReminders(matching:completion:)`](fetchreminders(matching_completion_)~d65a47.md) — Fetches reminders that match a given predicate.
- [`predicateForEvents(withStart:end:calendars:)`](predicateforevents(withstart_end_calendars_)~02a69f.md) — Creates a predicate to identify events that occur within a given date range.
- [`predicateForReminders(in:)`](predicateforreminders(in_)~0ae0e6.md) — Creates a predicate to identify all reminders in a collection of calendars.
- [`predicateForCompletedReminders(withCompletionDateStarting:ending:calendars:)`](predicateforcompletedreminders(withcompletiondatestarting_ending_calendars_)~7aaed7.md) — Creates a predicate to identify all completed reminders that occur within a given date range.
- [`predicateForIncompleteReminders(withDueDateStarting:ending:calendars:)`](predicateforincompletereminders(withduedatestarting_ending_calendars_)~297ab7.md) — Creates a predicate to identify all incomplete reminders that occur within a given date range.
- [`EKEventSearchCallback`](../ekeventsearchcallback.md) — The signature for a closure that operates on events when enumerating them.
