---
title: "DispatchSource.TimerFlags"
path: /documentation/dispatch/dispatchsource/timerflags
url: https://developer.apple.com/documentation/dispatch/dispatchsource/timerflags
kind: struct
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchSource.TimerFlags

*Structure*

Flags to use when configuring a timer dispatch source.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct TimerFlags
```

## Topics

### Timer Flags

- [`strict`](timerflags/strict.md) — The system makes its best effort to observe the timer’s specified leeway value, even if the value is smaller than the default leeway.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Creating a Timer Source

- [`makeTimerSource(flags:queue:)`](maketimersource(flags_queue_)~82d778.md) — Creates a new dispatch source object for monitoring timer events.
- [`DispatchSourceTimer`](../dispatchsourcetimer.md) — A dispatch source that submits the event handler block based on a timer.
