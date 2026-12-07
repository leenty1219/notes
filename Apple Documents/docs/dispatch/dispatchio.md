---
title: "DispatchIO"
path: /documentation/dispatch/dispatchio
url: https://developer.apple.com/documentation/dispatch/dispatchio
kind: class
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchIO

*Class*

An object that manages operations on a file descriptor using either stream-based or random-access semantics.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class DispatchIO
```

## Topics

### Creating a Dispatch I/O Object

- [`init(type:fileDescriptor:queue:cleanupHandler:)`](dispatchio/init(type_filedescriptor_queue_cleanuphandler_)~df1a11.md) — Creates a new I/O channel that accesses the specified file descriptor.
- [`init(type:path:oflag:mode:queue:cleanupHandler:)`](dispatchio/init(type_path_oflag_mode_queue_cleanuphandler_)-50rb0~05f2d3.md) — Creates a new I/O channel that accesses the file at the specified path, potentially creating that file in the process.
- [`init(type:io:queue:cleanupHandler:)`](dispatchio/init(type_io_queue_cleanuphandler_)~d1e881.md) — Creates a new I/O channel from an existing I/O channel.
- [`DispatchIO.StreamType`](dispatchio/streamtype.md) — The semantics for accessing the contents of a file descriptor.

### Reading from the File

- [`read(offset:length:queue:ioHandler:)`](dispatchio/read(offset_length_queue_iohandler_)~cf489a.md) — Schedules an asynchronous read operation on the specified channel.
- [`read(fromFileDescriptor:maxLength:runningHandlerOn:handler:)`](dispatchio/read(fromfiledescriptor_maxlength_runninghandleron_handler_)~c50630.md) — Schedules an asynchronous read operation using the specified file descriptor.

### Writing to the File

- [`write(offset:data:queue:ioHandler:)`](dispatchio/write(offset_data_queue_iohandler_)~9e2dff.md) — Schedules an asynchronous write operation for the specified channel.
- [`write(toFileDescriptor:data:runningHandlerOn:handler:)`](dispatchio/write(tofiledescriptor_data_runninghandleron_handler_)~7a03b8.md) — Schedules an asynchronous write operation to the specified file descriptor.

### Closing the File

- [`close(flags:)`](dispatchio/close(flags_)~8f1b6f.md) — Closes the channel to new read and write operations.
- [`DispatchIO.CloseFlags`](dispatchio/closeflags.md) — Additional flags to use when closing an I/O channel.

### Managing the File Descriptor

- [`fileDescriptor`](dispatchio/filedescriptor.md) — Returns the file descriptor associated with the specified channel.
- [`setLimit(highWater:)`](dispatchio/setlimit(highwater_)~97ba90.md) — Sets the maximum number of bytes to process before enqueueing a handler block.
- [`setLimit(lowWater:)`](dispatchio/setlimit(lowwater_)~a37bde.md) — Sets the minimum number of bytes to process before enqueueing a handler block.
- [`setInterval(interval:flags:)`](dispatchio/setinterval(interval_flags_)~5aef25.md) — Sets the interval, in nanoseconds, at which to invoke the I/O handlers for the channel.
- [`DispatchIO.IntervalFlags`](dispatchio/intervalflags.md) — The desired delivery behavior for interval events.

### Synchronizing File Operations

- [`barrier(execute:)`](dispatchio/barrier(execute_)~5da503.md) — Schedules a barrier operation on the specified channel.

### Initializers

- [`init(type:path:oflag:mode:queue:cleanupHandler:)`](dispatchio/init(type_path_oflag_mode_queue_cleanuphandler_)-25rlb~6fa15e.md)

## Relationships

### Inherits From

- [`DispatchObject`](dispatchobject.md) — The base class for most dispatch types.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### System Event Monitoring

- [`DispatchSource`](dispatchsource.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.
- [Dispatch Source](dispatch-source.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.
- [`DispatchData`](dispatchdata.md) — An object that manages a memory-based data buffer and exposes it as a contiguous block of memory.
- [`DispatchDataIterator`](dispatchdataiterator.md) — A byte-by-byte iterator over the contents of a dispatch data object.
- [Dispatch I/O](dispatch-i-o.md) — An object that manages operations on a file descriptor using either stream-based or random-access semantics.
- [Dispatch Data](dispatch-data.md) — An object that manages a memory-based data buffer and exposes it as a contiguous block of memory.
- [`DispatchSourceProtocol`](dispatchsourceprotocol.md) — Defines a common set of properties and methods that are shared with all dispatch source types.
