---
title: "Dispatch I/O"
path: /documentation/dispatch/dispatch-i-o
url: https://developer.apple.com/documentation/dispatch/dispatch-i-o
kind: collectionGroup
module: Dispatch
---

# Dispatch I/O

*API Collection*

An object that manages operations on a file descriptor using either stream-based or random-access semantics.

## Topics

### Creating a Dispatch I/O Object

- [`dispatch_io_t`](dispatch_io_t.md) — A dispatch I/O channel.

### Managing the File Descriptor

- [`fileDescriptor`](dispatchio/filedescriptor.md) — Returns the file descriptor associated with the specified channel.
- [`setLimit(lowWater:)`](dispatchio/setlimit(lowwater_)~a37bde.md) — Sets the minimum number of bytes to process before enqueueing a handler block.
- [`setLimit(highWater:)`](dispatchio/setlimit(highwater_)~97ba90.md) — Sets the maximum number of bytes to process before enqueueing a handler block.

### Synchronizing File Operations

- [`barrier(execute:)`](dispatchio/barrier(execute_)~5da503.md) — Schedules a barrier operation on the specified channel.

## See Also

### System Event Monitoring

- [`DispatchSource`](dispatchsource.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.
- [Dispatch Source](dispatch-source.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.
- [`DispatchIO`](dispatchio.md) — An object that manages operations on a file descriptor using either stream-based or random-access semantics.
- [`DispatchData`](dispatchdata.md) — An object that manages a memory-based data buffer and exposes it as a contiguous block of memory.
- [`DispatchDataIterator`](dispatchdataiterator.md) — A byte-by-byte iterator over the contents of a dispatch data object.
- [Dispatch Data](dispatch-data.md) — An object that manages a memory-based data buffer and exposes it as a contiguous block of memory.
- [`DispatchSourceProtocol`](dispatchsourceprotocol.md) — Defines a common set of properties and methods that are shared with all dispatch source types.
