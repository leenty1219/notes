---
title: "EKEventSearchCallback"
path: /documentation/eventkit/ekeventsearchcallback
url: https://developer.apple.com/documentation/eventkit/ekeventsearchcallback
kind: typealias
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKEventSearchCallback

*Type Alias*

The signature for a closure that operates on events when enumerating them.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
typealias EKEventSearchCallback = (EKEvent, UnsafeMutablePointer<ObjCBool>) -> Void
```

## Parameters

- `event`: An event object to operate on.
- `stop`: A pointer to a Boolean value. Set this value to [`true`](../swift/true.md) to stop enumerating events.

## See Also

### Searching calendars

- [`enumerateEvents(matching:using:)`](ekeventstore/enumerateevents(matching_using_)~baa586.md) — Finds all events that match a given predicate and calls a given callback for each event found.
- [`events(matching:)`](ekeventstore/events(matching_)~63bd6a.md) — Finds all events that match a given predicate.
- [`fetchReminders(matching:completion:)`](ekeventstore/fetchreminders(matching_completion_)~d65a47.md) — Fetches reminders that match a given predicate.
- [`cancelFetchRequest(_:)`](ekeventstore/cancelfetchrequest(__)~aa4a1c.md) — Cancels the request to fetch reminders.
- [`predicateForEvents(withStart:end:calendars:)`](ekeventstore/predicateforevents(withstart_end_calendars_)~02a69f.md) — Creates a predicate to identify events that occur within a given date range.
- [`predicateForReminders(in:)`](ekeventstore/predicateforreminders(in_)~0ae0e6.md) — Creates a predicate to identify all reminders in a collection of calendars.
- [`predicateForCompletedReminders(withCompletionDateStarting:ending:calendars:)`](ekeventstore/predicateforcompletedreminders(withcompletiondatestarting_ending_calendars_)~7aaed7.md) — Creates a predicate to identify all completed reminders that occur within a given date range.
- [`predicateForIncompleteReminders(withDueDateStarting:ending:calendars:)`](ekeventstore/predicateforincompletereminders(withduedatestarting_ending_calendars_)~297ab7.md) — Creates a predicate to identify all incomplete reminders that occur within a given date range.
