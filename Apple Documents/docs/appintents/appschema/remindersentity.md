---
title: "AppSchema.RemindersEntity"
path: /documentation/appintents/appschema/remindersentity
url: https://developer.apple.com/documentation/appintents/appschema/remindersentity
kind: protocol
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# AppSchema.RemindersEntity

*Protocol*

Identifies entity schemas in the reminders domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
protocol RemindersEntity : AppSchema.Kind
```

## Topics

### Instance Properties

- [`group`](remindersentity/group.md) — An entity schema for a group.
- [`list`](remindersentity/list.md) — An entity schema for a list.
- [`locationTrigger`](remindersentity/locationtrigger.md) — An entity schema for a location trigger.
- [`reminder`](remindersentity/reminder.md) — An entity schema for a reminder.
- [`section`](remindersentity/section.md) — An entity schema for a section.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Entity`](entity.md)

## See Also

### Content and parameter types

- [`group`](remindersentity/group.md) — An entity schema for a group.
- [`list`](remindersentity/list.md) — An entity schema for a list.
- [`locationTrigger`](remindersentity/locationtrigger.md) — An entity schema for a location trigger.
- [`reminder`](remindersentity/reminder.md) — An entity schema for a reminder.
- [`section`](remindersentity/section.md) — An entity schema for a section.
