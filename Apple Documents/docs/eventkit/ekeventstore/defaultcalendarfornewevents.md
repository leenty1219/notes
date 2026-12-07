---
title: "defaultCalendarForNewEvents"
path: /documentation/eventkit/ekeventstore/defaultcalendarfornewevents
url: https://developer.apple.com/documentation/eventkit/ekeventstore/defaultcalendarfornewevents
kind: property
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# defaultCalendarForNewEvents

*Instance Property*

The calendar that events are added to by default, as specified by user settings.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var defaultCalendarForNewEvents: EKCalendar? { get }
```

## See Also

### Accessing calendars

- [`defaultCalendarForNewReminders()`](defaultcalendarfornewreminders().md) — Identifies the default calendar for adding reminders to, as specified by user settings.
- [`calendars(for:)`](calendars(for_)~9c736f.md) — Identifies the calendars that support a given entity type, such as reminders or events.
- [`calendar(withIdentifier:)`](calendar(withidentifier_)~a8e16e.md) — Locates a calendar with the specified identifier.
- [`saveCalendar(_:commit:)`](savecalendar(__commit_)~7ba42d.md) — Saves a calendar to the event store by either committing or batching the changes.
- [`removeCalendar(_:commit:)`](removecalendar(__commit_)~3e070d.md) — Removes a calendar from the event store by either committing or batching the changes.
- [`calendars`](calendars.md) — The calendars associated with the event store. *(deprecated)*
