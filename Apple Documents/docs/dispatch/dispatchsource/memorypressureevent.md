---
title: "DispatchSource.MemoryPressureEvent"
path: /documentation/dispatch/dispatchsource/memorypressureevent
url: https://developer.apple.com/documentation/dispatch/dispatchsource/memorypressureevent
kind: struct
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchSource.MemoryPressureEvent

*Structure*

Memory pressure events.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct MemoryPressureEvent
```

## Topics

### Memory Pressure Event Flags

- [`all`](memorypressureevent/all.md) — All memory pressure events.
- [`normal`](memorypressureevent/normal.md) — An event indicating that the system memory pressure condition changed to normal.
- [`warning`](memorypressureevent/warning.md) — An event indicating that the system memory pressure condition changed to warning.
- [`critical`](memorypressureevent/critical.md) — An event indicating that the system memory pressure condition changed to critical.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Creating a Memory Pressure Source

- [`makeMemoryPressureSource(eventMask:queue:)`](makememorypressuresource(eventmask_queue_)~38c592.md) — Creates a new dispatch source object that monitors the system for changes in the memory pressure condition.
- [`DispatchSourceMemoryPressure`](../dispatchsourcememorypressure.md) — A dispatch source that monitors the system for changes in the memory pressure condition.
