---
title: "DispatchSource.ProcessEvent"
path: /documentation/dispatch/dispatchsource/processevent
url: https://developer.apple.com/documentation/dispatch/dispatchsource/processevent
kind: struct
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchSource.ProcessEvent

*Structure*

Events related to a process.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct ProcessEvent
```

## Topics

### Process Event Flags

- [`all`](processevent/all.md) — All process-related events.
- [`exec`](processevent/exec.md) — The process became another executable image.
- [`exit`](processevent/exit.md) — The process has exited (perhaps cleanly, perhaps not).
- [`fork`](processevent/fork.md) — The process created one or more child processes.
- [`signal`](processevent/signal.md) — The process received a UNIX signal.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Creating a Process Source

- [`makeProcessSource(identifier:eventMask:queue:)`](makeprocesssource(identifier_eventmask_queue_)~f116a9.md) — Creates a new dispatch source object for monitoring the specified process.
- [`DispatchSourceProcess`](../dispatchsourceprocess.md) — A dispatch source that monitors an external process for events.
