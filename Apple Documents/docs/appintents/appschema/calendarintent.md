---
title: "AppSchema.CalendarIntent"
path: /documentation/appintents/appschema/calendarintent
url: https://developer.apple.com/documentation/appintents/appschema/calendarintent
kind: protocol
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# AppSchema.CalendarIntent

*Protocol*

Identifies intent schemas in the calendar domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
protocol CalendarIntent : AppSchema.Kind
```

## Topics

### Instance Properties

- [`createEvent`](calendarintent/createevent.md) — An intent schema that creates a calendar event.
- [`deleteEvent`](calendarintent/deleteevent.md) — An intent schema that deletes a calendar event.
- [`updateEvent`](calendarintent/updateevent.md) — An intent schema that updates a calendar event.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Intent`](intent.md)

## See Also

### Actions

- [`createEvent`](calendarintent/createevent.md) — An intent schema that creates a calendar event.
- [`deleteEvent`](calendarintent/deleteevent.md) — An intent schema that deletes a calendar event.
- [`updateEvent`](calendarintent/updateevent.md) — An intent schema that updates a calendar event.
