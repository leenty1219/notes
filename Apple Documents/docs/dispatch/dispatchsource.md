---
title: "DispatchSource"
path: /documentation/dispatch/dispatchsource
url: https://developer.apple.com/documentation/dispatch/dispatchsource
kind: class
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchSource

*Class*

An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class DispatchSource
```

## Overview

Use the methods of this class to construct new dispatch sources of the appropriate types.

## Topics

### Managing Common Dispatch Source Properties

- [`DispatchSourceProtocol`](dispatchsourceprotocol.md) — Defines a common set of properties and methods that are shared with all dispatch source types.

### Creating a Timer Source

- [`makeTimerSource(flags:queue:)`](dispatchsource/maketimersource(flags_queue_)~82d778.md) — Creates a new dispatch source object for monitoring timer events.
- [`DispatchSourceTimer`](dispatchsourcetimer.md) — A dispatch source that submits the event handler block based on a timer.
- [`DispatchSource.TimerFlags`](dispatchsource/timerflags.md) — Flags to use when configuring a timer dispatch source.

### Creating a File System Source

- [`makeReadSource(fileDescriptor:queue:)`](dispatchsource/makereadsource(filedescriptor_queue_)~9cb235.md) — Creates a new dispatch source object for reading bytes from the specified file.
- [`makeWriteSource(fileDescriptor:queue:)`](dispatchsource/makewritesource(filedescriptor_queue_)~6186b1.md) — Creates a new dispatch source object for writing data to the specified file.
- [`makeFileSystemObjectSource(fileDescriptor:eventMask:queue:)`](dispatchsource/makefilesystemobjectsource(filedescriptor_eventmask_queue_)~2555ce.md) — Creates a new dispatch source object for monitoring file-system events.
- [`DispatchSourceRead`](dispatchsourceread.md) — A dispatch source object for reading data from a file descriptor.
- [`DispatchSourceWrite`](dispatchsourcewrite.md) — A dispatch source object for writing data to a file descriptor.
- [`DispatchSourceFileSystemObject`](dispatchsourcefilesystemobject.md) — A dispatch source that monitors events associated with a file descriptor.
- [`DispatchSource.FileSystemEvent`](dispatchsource/filesystemevent.md) — Events involving a change to a file system object.

### Creating a Process Source

- [`makeProcessSource(identifier:eventMask:queue:)`](dispatchsource/makeprocesssource(identifier_eventmask_queue_)~f116a9.md) — Creates a new dispatch source object for monitoring the specified process.
- [`DispatchSourceProcess`](dispatchsourceprocess.md) — A dispatch source that monitors an external process for events.
- [`DispatchSource.ProcessEvent`](dispatchsource/processevent.md) — Events related to a process.

### Creating a Memory Pressure Source

- [`makeMemoryPressureSource(eventMask:queue:)`](dispatchsource/makememorypressuresource(eventmask_queue_)~38c592.md) — Creates a new dispatch source object that monitors the system for changes in the memory pressure condition.
- [`DispatchSourceMemoryPressure`](dispatchsourcememorypressure.md) — A dispatch source that monitors the system for changes in the memory pressure condition.
- [`DispatchSource.MemoryPressureEvent`](dispatchsource/memorypressureevent.md) — Memory pressure events.

### Creating a Signal Source

- [`makeSignalSource(signal:queue:)`](dispatchsource/makesignalsource(signal_queue_)~857c5f.md) — Creates a new dispatch source object that monitors the arrival of a UNIX signal.
- [`DispatchSourceSignal`](dispatchsourcesignal.md) — A dispatch source that monitors the current process for UNIX signals.

### Creating a Mach Port Source

- [`makeMachReceiveSource(port:queue:)`](dispatchsource/makemachreceivesource(port_queue_)~896544.md) — Creates a new dispatch source object for monitoring a Mach port for pending messages.
- [`makeMachSendSource(port:eventMask:queue:)`](dispatchsource/makemachsendsource(port_eventmask_queue_)~403d1b.md) — A dispatch source that monitors a Mach port for dead name notifications.
- [`DispatchSourceMachReceive`](dispatchsourcemachreceive.md) — A dispatch source that monitors a Mach port for pending messages.
- [`DispatchSourceMachSend`](dispatchsourcemachsend.md) — A dispatch source that monitors a Mach port for dead name notifications, indicating that a send right no longer has a corresponding receive right.
- [`DispatchSource.MachSendEvent`](dispatchsource/machsendevent.md) — Mach-related events.

### Creating a Custom Source

- [`makeUserDataAddSource(queue:)`](dispatchsource/makeuserdataaddsource(queue_)~c55f8f.md) — Creates a new dispatch source object that you use to coalesce custom app data using an AND operator.
- [`makeUserDataOrSource(queue:)`](dispatchsource/makeuserdataorsource(queue_)~29bf10.md) — Creates a new dispatch source object that you use to coalesce custom app data using an OR operator.
- [`makeUserDataReplaceSource(queue:)`](dispatchsource/makeuserdatareplacesource(queue_)~d74e04.md) — Creates a new dispatch source object that you use to track custom app data.
- [`DispatchSourceUserDataAdd`](dispatchsourceuserdataadd.md) — A dispatch source that coalesces data you provide using an AND operation.
- [`DispatchSourceUserDataOr`](dispatchsourceuserdataor.md) — A dispatch source that coalesces data you provide using an OR operation.
- [`DispatchSourceUserDataReplace`](dispatchsourceuserdatareplace.md) — A dispatch source that replaces any pending data with the new value you provide.

## Relationships

### Inherits From

- [`DispatchObject`](dispatchobject.md) — The base class for most dispatch types.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DispatchSourceFileSystemObject`](dispatchsourcefilesystemobject.md) — A dispatch source that monitors events associated with a file descriptor.
- [`DispatchSourceMachReceive`](dispatchsourcemachreceive.md) — A dispatch source that monitors a Mach port for pending messages.
- [`DispatchSourceMachSend`](dispatchsourcemachsend.md) — A dispatch source that monitors a Mach port for dead name notifications, indicating that a send right no longer has a corresponding receive right.
- [`DispatchSourceMemoryPressure`](dispatchsourcememorypressure.md) — A dispatch source that monitors the system for changes in the memory pressure condition.
- [`DispatchSourceProcess`](dispatchsourceprocess.md) — A dispatch source that monitors an external process for events.
- [`DispatchSourceProtocol`](dispatchsourceprotocol.md) — Defines a common set of properties and methods that are shared with all dispatch source types.
- [`DispatchSourceRead`](dispatchsourceread.md) — A dispatch source object for reading data from a file descriptor.
- [`DispatchSourceSignal`](dispatchsourcesignal.md) — A dispatch source that monitors the current process for UNIX signals.
- [`DispatchSourceTimer`](dispatchsourcetimer.md) — A dispatch source that submits the event handler block based on a timer.
- [`DispatchSourceUserDataAdd`](dispatchsourceuserdataadd.md) — A dispatch source that coalesces data you provide using an AND operation.
- [`DispatchSourceUserDataOr`](dispatchsourceuserdataor.md) — A dispatch source that coalesces data you provide using an OR operation.
- [`DispatchSourceUserDataReplace`](dispatchsourceuserdatareplace.md) — A dispatch source that replaces any pending data with the new value you provide.
- [`DispatchSourceWrite`](dispatchsourcewrite.md) — A dispatch source object for writing data to a file descriptor.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### System Event Monitoring

- [Dispatch Source](dispatch-source.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.
- [`DispatchIO`](dispatchio.md) — An object that manages operations on a file descriptor using either stream-based or random-access semantics.
- [`DispatchData`](dispatchdata.md) — An object that manages a memory-based data buffer and exposes it as a contiguous block of memory.
- [`DispatchDataIterator`](dispatchdataiterator.md) — A byte-by-byte iterator over the contents of a dispatch data object.
- [Dispatch I/O](dispatch-i-o.md) — An object that manages operations on a file descriptor using either stream-based or random-access semantics.
- [Dispatch Data](dispatch-data.md) — An object that manages a memory-based data buffer and exposes it as a contiguous block of memory.
- [`DispatchSourceProtocol`](dispatchsourceprotocol.md) — Defines a common set of properties and methods that are shared with all dispatch source types.
