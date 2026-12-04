---
title: "calendar(withIdentifier:)"
path: /documentation/eventkit/ekeventstore/calendar(withidentifier:)
url: https://developer.apple.com/documentation/eventkit/ekeventstore/calendar(withidentifier:)
kind: method
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# calendar(withIdentifier:)

*Instance Method*

Locates a calendar with the specified identifier.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
func calendar(withIdentifier identifier: String) -> EKCalendar?
```

## Parameters

- `identifier`: The calendar’s unique identifier.

## Return Value

A calendar with a [`calendarIdentifier`](../ekcalendar/calendaridentifier.md) that matches the specified identifier.

## See Also

### Accessing calendars

- [`defaultCalendarForNewEvents`](defaultcalendarfornewevents.md) — The calendar that events are added to by default, as specified by user settings.
- [`defaultCalendarForNewReminders()`](defaultcalendarfornewreminders().md) — Identifies the default calendar for adding reminders to, as specified by user settings.
- [`calendars(for:)`](calendars(for_)~9c736f.md) — Identifies the calendars that support a given entity type, such as reminders or events.
- [`saveCalendar(_:commit:)`](savecalendar(__commit_)~7ba42d.md) — Saves a calendar to the event store by either committing or batching the changes.
- [`removeCalendar(_:commit:)`](removecalendar(__commit_)~3e070d.md) — Removes a calendar from the event store by either committing or batching the changes.
- [`calendars`](calendars.md) — The calendars associated with the event store. *(deprecated)*
