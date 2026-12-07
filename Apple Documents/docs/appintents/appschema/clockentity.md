---
title: "AppSchema.ClockEntity"
path: /documentation/appintents/appschema/clockentity
url: https://developer.apple.com/documentation/appintents/appschema/clockentity
kind: protocol
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# AppSchema.ClockEntity

*Protocol*

Identifies entity schemas in the clock domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
protocol ClockEntity : AppSchema.Kind
```

## Topics

### Instance Properties

- [`alarm`](clockentity/alarm.md) — An entity schema for an alarm.
- [`stopwatch`](clockentity/stopwatch.md) — An entity schema for a stopwatch.
- [`timer`](clockentity/timer.md) — An entity schema for a timer.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Entity`](entity.md)

## See Also

### Content and parameter types

- [`alarm`](clockentity/alarm.md) — An entity schema for an alarm.
- [`timer`](clockentity/timer.md) — An entity schema for a timer.
