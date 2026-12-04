---
title: "AppSchema.ClockEnum"
path: /documentation/appintents/appschema/clockenum
url: https://developer.apple.com/documentation/appintents/appschema/clockenum
kind: protocol
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# AppSchema.ClockEnum

*Protocol*

Identifies enum schemas in the clock domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
protocol ClockEnum : AppSchema.Kind
```

## Topics

### Instance Properties

- [`alarmTriggerState`](clockenum/alarmtriggerstate.md) — An enum schema for an alarm trigger state parameter.
- [`stopwatchState`](clockenum/stopwatchstate.md) — An enum schema for a stopwatch state parameter.
- [`timerState`](clockenum/timerstate.md) — An enum schema for a timer state parameter.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Enum`](enum.md)

## See Also

### Types for static parameters

- [`alarmTriggerState`](clockenum/alarmtriggerstate.md) — An enum schema for an alarm trigger state parameter.
- [`timerState`](clockenum/timerstate.md) — An enum schema for a timer state parameter.
