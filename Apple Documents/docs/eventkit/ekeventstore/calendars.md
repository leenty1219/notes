---
title: "calendars"
path: /documentation/eventkit/ekeventstore/calendars
url: https://developer.apple.com/documentation/eventkit/ekeventstore/calendars
kind: property
module: EventKit
platforms: "watchOS 2.0+ (deprecated 2.0)"
---

# calendars

*Instance Property*

The calendars associated with the event store.

**Availability:** watchOS 2.0+ (deprecated 2.0)

```swift
var calendars: [EKCalendar] { get }
```

## Mentioned in

- [Creating events and reminders](../creating-events-and-reminders.md)

## See Also

### Accessing calendars

- [`defaultCalendarForNewEvents`](defaultcalendarfornewevents.md) — The calendar that events are added to by default, as specified by user settings.
- [`defaultCalendarForNewReminders()`](defaultcalendarfornewreminders().md) — Identifies the default calendar for adding reminders to, as specified by user settings.
- [`calendars(for:)`](calendars(for_)~9c736f.md) — Identifies the calendars that support a given entity type, such as reminders or events.
- [`calendar(withIdentifier:)`](calendar(withidentifier_)~a8e16e.md) — Locates a calendar with the specified identifier.
- [`saveCalendar(_:commit:)`](savecalendar(__commit_)~7ba42d.md) — Saves a calendar to the event store by either committing or batching the changes.
- [`removeCalendar(_:commit:)`](removecalendar(__commit_)~3e070d.md) — Removes a calendar from the event store by either committing or batching the changes.
