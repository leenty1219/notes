---
title: "AppSchema.RemindersEnum"
path: /documentation/appintents/appschema/remindersenum
url: https://developer.apple.com/documentation/appintents/appschema/remindersenum
kind: protocol
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# AppSchema.RemindersEnum

*Protocol*

Identifies enum schemas in the reminders domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
protocol RemindersEnum : AppSchema.Kind
```

## Topics

### Instance Properties

- [`listType`](remindersenum/listtype.md) — An enum schema for a list type parameter.
- [`locationTriggerEvent`](remindersenum/locationtriggerevent.md) — An enum schema for a location trigger event parameter.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Enum`](enum.md)

## See Also

### Types for static parameters

- [`listType`](remindersenum/listtype.md) — An enum schema for a list type parameter.
- [`locationTriggerEvent`](remindersenum/locationtriggerevent.md) — An enum schema for a location trigger event parameter.
