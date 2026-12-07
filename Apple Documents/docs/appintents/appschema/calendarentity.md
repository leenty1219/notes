---
title: "AppSchema.CalendarEntity"
path: /documentation/appintents/appschema/calendarentity
url: https://developer.apple.com/documentation/appintents/appschema/calendarentity
kind: protocol
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# AppSchema.CalendarEntity

*Protocol*

Identifies entity schemas in the calendar domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
protocol CalendarEntity : AppSchema.Kind
```

## Topics

### Instance Properties

- [`attendee`](calendarentity/attendee.md) — An entity schema for an attendee.
- [`calendar`](calendarentity/calendar.md) — An entity schema for a calendar.
- [`event`](calendarentity/event.md) — An entity schema for an event.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Entity`](entity.md)

## See Also

### Content and parameter types

- [`attendee`](calendarentity/attendee.md) — An entity schema for an attendee.
- [`calendar`](calendarentity/calendar.md) — An entity schema for a calendar.
- [`event`](calendarentity/event.md) — An entity schema for an event.
