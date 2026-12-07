---
title: "AppSchema.RemindersIntent"
path: /documentation/appintents/appschema/remindersintent
url: https://developer.apple.com/documentation/appintents/appschema/remindersintent
kind: protocol
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# AppSchema.RemindersIntent

*Protocol*

Identifies intent schemas in the reminders domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
protocol RemindersIntent : AppSchema.Kind
```

## Topics

### Instance Properties

- [`createList`](remindersintent/createlist.md) — An intent schema that creates a new reminder list.
- [`createReminder`](remindersintent/createreminder.md) — An intent schema that creates a new reminder.
- [`createSection`](remindersintent/createsection.md) — An intent schema that creates a new reminder list section.
- [`deleteReminders`](remindersintent/deletereminders.md) — An intent schema that deletes reminders.
- [`updateReminder`](remindersintent/updatereminder.md) — An intent schema that updates a reminder.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Intent`](intent.md)
