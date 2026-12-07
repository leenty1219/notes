---
title: "DispatchSourceProtocol"
path: /documentation/dispatch/dispatchsourceprotocol
url: https://developer.apple.com/documentation/dispatch/dispatchsourceprotocol
kind: protocol
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchSourceProtocol

*Protocol*

Defines a common set of properties and methods that are shared with all dispatch source types.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol DispatchSourceProtocol : NSObjectProtocol
```

## Overview

You do not adopt this protocol in your objects. Instead, use the [`makeSignalSource(signal:queue:)`](dispatchsource/makesignalsource(signal_queue_)~857c5f.md) method to create an object that adopts this protocol.

## Topics

### Activating, Suspending, and Resuming a Source

- [`activate()`](dispatchsourceprotocol/activate().md) — Activates the dispatch source.
- [`suspend()`](dispatchsourceprotocol/suspend().md) — Suspends the dispatch source.
- [`resume()`](dispatchsourceprotocol/resume().md) — Resumes the dispatch source.

### Canceling a Dispatch Source

- [`cancel()`](dispatchsourceprotocol/cancel().md) — Asynchronously cancels the dispatch source, preventing any further invocation of its event handler block.
- [`isCancelled`](dispatchsourceprotocol/iscancelled.md) — Returns a Boolean indicating whether the given dispatch source has been canceled.
- [`setCancelHandler(handler:)`](dispatchsourceprotocol/setcancelhandler(handler_)~af0643.md) — Sets the cancellation handler block for the dispatch source.
- [`setCancelHandler(qos:flags:handler:)`](dispatchsourceprotocol/setcancelhandler(qos_flags_handler_)~1c559a.md) — Sets the cancellation handler block for the dispatch source with the specified quality-of-service class and work item options.

### Installing Event Handlers

- [`setEventHandler(handler:)`](dispatchsourceprotocol/seteventhandler(handler_)~a50d5c.md) — Sets the event handler work item for the dispatch source.
- [`setEventHandler(qos:flags:handler:)`](dispatchsourceprotocol/seteventhandler(qos_flags_handler_)~95c76a.md)
- [`setRegistrationHandler(handler:)`](dispatchsourceprotocol/setregistrationhandler(handler_)~d7bea7.md) — Sets the registration handler work item for the dispatch source.
- [`setRegistrationHandler(qos:flags:handler:)`](dispatchsourceprotocol/setregistrationhandler(qos_flags_handler_)~227c65.md)
- [`DispatchSourceProtocol.DispatchSourceHandler`](dispatchsourceprotocol/dispatchsourcehandler.md)

### Getting the Dispatch Source Attributes

- [`handle`](dispatchsourceprotocol/handle.md) — Returns the underlying system handle associated with the specified dispatch source.
- [`data`](dispatchsourceprotocol/data.md) — Returns pending data for the dispatch source.
- [`mask`](dispatchsourceprotocol/mask.md) — Returns the mask of events monitored by the dispatch source.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Inherited By

- [`DispatchSourceFileSystemObject`](dispatchsourcefilesystemobject.md) — A dispatch source that monitors events associated with a file descriptor.
- [`DispatchSourceMachReceive`](dispatchsourcemachreceive.md) — A dispatch source that monitors a Mach port for pending messages.
- [`DispatchSourceMachSend`](dispatchsourcemachsend.md) — A dispatch source that monitors a Mach port for dead name notifications, indicating that a send right no longer has a corresponding receive right.
- [`DispatchSourceMemoryPressure`](dispatchsourcememorypressure.md) — A dispatch source that monitors the system for changes in the memory pressure condition.
- [`DispatchSourceProcess`](dispatchsourceprocess.md) — A dispatch source that monitors an external process for events.
- [`DispatchSourceRead`](dispatchsourceread.md) — A dispatch source object for reading data from a file descriptor.
- [`DispatchSourceSignal`](dispatchsourcesignal.md) — A dispatch source that monitors the current process for UNIX signals.
- [`DispatchSourceTimer`](dispatchsourcetimer.md) — A dispatch source that submits the event handler block based on a timer.
- [`DispatchSourceUserDataAdd`](dispatchsourceuserdataadd.md) — A dispatch source that coalesces data you provide using an AND operation.
- [`DispatchSourceUserDataOr`](dispatchsourceuserdataor.md) — A dispatch source that coalesces data you provide using an OR operation.
- [`DispatchSourceUserDataReplace`](dispatchsourceuserdatareplace.md) — A dispatch source that replaces any pending data with the new value you provide.
- [`DispatchSourceWrite`](dispatchsourcewrite.md) — A dispatch source object for writing data to a file descriptor.

### Conforming Types

- [`DispatchSource`](dispatchsource.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.

## See Also

### System Event Monitoring

- [`DispatchSource`](dispatchsource.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.
- [Dispatch Source](dispatch-source.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.
- [`DispatchIO`](dispatchio.md) — An object that manages operations on a file descriptor using either stream-based or random-access semantics.
- [`DispatchData`](dispatchdata.md) — An object that manages a memory-based data buffer and exposes it as a contiguous block of memory.
- [`DispatchDataIterator`](dispatchdataiterator.md) — A byte-by-byte iterator over the contents of a dispatch data object.
- [Dispatch I/O](dispatch-i-o.md) — An object that manages operations on a file descriptor using either stream-based or random-access semantics.
- [Dispatch Data](dispatch-data.md) — An object that manages a memory-based data buffer and exposes it as a contiguous block of memory.
