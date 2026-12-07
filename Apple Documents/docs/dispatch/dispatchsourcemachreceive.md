---
title: "DispatchSourceMachReceive"
path: /documentation/dispatch/dispatchsourcemachreceive
url: https://developer.apple.com/documentation/dispatch/dispatchsourcemachreceive
kind: protocol
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchSourceMachReceive

*Protocol*

A dispatch source that monitors a Mach port for pending messages.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol DispatchSourceMachReceive : DispatchSourceProtocol, Sendable
```

## Overview

You do not adopt this protocol in your objects. Instead, use the [`makeMachReceiveSource(port:queue:)`](dispatchsource/makemachreceivesource(port_queue_)~896544.md) method to create an object that adopts this protocol.

## Topics

### Getting the Mach Port Handle

- [`handle`](dispatchsourcemachreceive/handle.md)

## Relationships

### Inherits From

- [`DispatchSourceProtocol`](dispatchsourceprotocol.md) — Defines a common set of properties and methods that are shared with all dispatch source types.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`DispatchSource`](dispatchsource.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.

## See Also

### Creating a Mach Port Source

- [`makeMachReceiveSource(port:queue:)`](dispatchsource/makemachreceivesource(port_queue_)~896544.md) — Creates a new dispatch source object for monitoring a Mach port for pending messages.
- [`makeMachSendSource(port:eventMask:queue:)`](dispatchsource/makemachsendsource(port_eventmask_queue_)~403d1b.md) — A dispatch source that monitors a Mach port for dead name notifications.
- [`DispatchSourceMachSend`](dispatchsourcemachsend.md) — A dispatch source that monitors a Mach port for dead name notifications, indicating that a send right no longer has a corresponding receive right.
- [`DispatchSource.MachSendEvent`](dispatchsource/machsendevent.md) — Mach-related events.
