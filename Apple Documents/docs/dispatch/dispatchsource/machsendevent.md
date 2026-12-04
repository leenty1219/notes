---
title: "DispatchSource.MachSendEvent"
path: /documentation/dispatch/dispatchsource/machsendevent
url: https://developer.apple.com/documentation/dispatch/dispatchsource/machsendevent
kind: struct
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchSource.MachSendEvent

*Structure*

Mach-related events.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct MachSendEvent
```

## Topics

### Mach Event Flags

- [`dead`](machsendevent/dead.md) — The receive right corresponding to the given send right was destroyed.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Creating a Mach Port Source

- [`makeMachReceiveSource(port:queue:)`](makemachreceivesource(port_queue_)~896544.md) — Creates a new dispatch source object for monitoring a Mach port for pending messages.
- [`makeMachSendSource(port:eventMask:queue:)`](makemachsendsource(port_eventmask_queue_)~403d1b.md) — A dispatch source that monitors a Mach port for dead name notifications.
- [`DispatchSourceMachReceive`](../dispatchsourcemachreceive.md) — A dispatch source that monitors a Mach port for pending messages.
- [`DispatchSourceMachSend`](../dispatchsourcemachsend.md) — A dispatch source that monitors a Mach port for dead name notifications, indicating that a send right no longer has a corresponding receive right.
