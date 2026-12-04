---
title: "predicateForCompletedReminders(withCompletionDateStarting:ending:calendars:)"
path: /documentation/eventkit/ekeventstore/predicateforcompletedreminders(withcompletiondatestarting:ending:calendars:)
url: https://developer.apple.com/documentation/eventkit/ekeventstore/predicateforcompletedreminders(withcompletiondatestarting:ending:calendars:)
kind: method
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# predicateForCompletedReminders(withCompletionDateStarting:ending:calendars:)

*Instance Method*

Creates a predicate to identify all completed reminders that occur within a given date range.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
func predicateForCompletedReminders(withCompletionDateStarting startDate: Date?, ending endDate: Date?, calendars: [EKCalendar]?) -> NSPredicate
```

## Parameters

- `startDate`: The start date of the range of reminders fetched, or `nil` for all completed reminders before `endDate`.
- `endDate`: The end date of the range of reminders fetched, or `nil` for all completed reminders after `startDate`.
- `calendars`: An array of calendars to search.

## Return Value

A predicate to use when calling [`fetchReminders(matching:completion:)`](fetchreminders(matching_completion_)~d65a47.md).

## Mentioned in

- [Retrieving events and reminders](../retrieving-events-and-reminders.md)

## Discussion

Pass `nil` for both `startDate` and `endDate` to get all complete reminders in the specified calendars.

## See Also

### Searching calendars

- [`enumerateEvents(matching:using:)`](enumerateevents(matching_using_)~baa586.md) — Finds all events that match a given predicate and calls a given callback for each event found.
- [`events(matching:)`](events(matching_)~63bd6a.md) — Finds all events that match a given predicate.
- [`fetchReminders(matching:completion:)`](fetchreminders(matching_completion_)~d65a47.md) — Fetches reminders that match a given predicate.
- [`cancelFetchRequest(_:)`](cancelfetchrequest(__)~aa4a1c.md) — Cancels the request to fetch reminders.
- [`predicateForEvents(withStart:end:calendars:)`](predicateforevents(withstart_end_calendars_)~02a69f.md) — Creates a predicate to identify events that occur within a given date range.
- [`predicateForReminders(in:)`](predicateforreminders(in_)~0ae0e6.md) — Creates a predicate to identify all reminders in a collection of calendars.
- [`predicateForIncompleteReminders(withDueDateStarting:ending:calendars:)`](predicateforincompletereminders(withduedatestarting_ending_calendars_)~297ab7.md) — Creates a predicate to identify all incomplete reminders that occur within a given date range.
- [`EKEventSearchCallback`](../ekeventsearchcallback.md) — The signature for a closure that operates on events when enumerating them.
