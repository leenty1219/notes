---
title: "calendars(for:)"
path: /documentation/eventkit/ekeventstore/calendars(for:)
url: https://developer.apple.com/documentation/eventkit/ekeventstore/calendars(for:)
kind: method
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# calendars(for:)

*Instance Method*

Identifies the calendars that support a given entity type, such as reminders or events.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
func calendars(for entityType: EKEntityType) -> [EKCalendar]
```

## Parameters

- `entityType`: The calendar’s entity type.

## Return Value

An array of calendars that support the specified entity type.

## Mentioned in

- [Retrieving events and reminders](../retrieving-events-and-reminders.md)

## See Also

### Accessing calendars

- [`defaultCalendarForNewEvents`](defaultcalendarfornewevents.md) — The calendar that events are added to by default, as specified by user settings.
- [`defaultCalendarForNewReminders()`](defaultcalendarfornewreminders().md) — Identifies the default calendar for adding reminders to, as specified by user settings.
- [`calendar(withIdentifier:)`](calendar(withidentifier_)~a8e16e.md) — Locates a calendar with the specified identifier.
- [`saveCalendar(_:commit:)`](savecalendar(__commit_)~7ba42d.md) — Saves a calendar to the event store by either committing or batching the changes.
- [`removeCalendar(_:commit:)`](removecalendar(__commit_)~3e070d.md) — Removes a calendar from the event store by either committing or batching the changes.
- [`calendars`](calendars.md) — The calendars associated with the event store. *(deprecated)*
