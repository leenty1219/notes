---
title: "Dispatch Source"
path: /documentation/dispatch/dispatch-source
url: https://developer.apple.com/documentation/dispatch/dispatch-source
kind: collectionGroup
module: Dispatch
---

# Dispatch Source

*API Collection*

An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.

## Topics

### Creating a Dispatch Source

- [`dispatch_source_t`](dispatch_source_t.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.

### Getting Dispatch Source Attributes

- [`dispatch_source_mach_recv_flags_t`](dispatch_source_mach_recv_flags_t.md) — Mach receive-right flags.

## See Also

### System Event Monitoring

- [`DispatchSource`](dispatchsource.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.
- [`DispatchIO`](dispatchio.md) — An object that manages operations on a file descriptor using either stream-based or random-access semantics.
- [`DispatchData`](dispatchdata.md) — An object that manages a memory-based data buffer and exposes it as a contiguous block of memory.
- [`DispatchDataIterator`](dispatchdataiterator.md) — A byte-by-byte iterator over the contents of a dispatch data object.
- [Dispatch I/O](dispatch-i-o.md) — An object that manages operations on a file descriptor using either stream-based or random-access semantics.
- [Dispatch Data](dispatch-data.md) — An object that manages a memory-based data buffer and exposes it as a contiguous block of memory.
- [`DispatchSourceProtocol`](dispatchsourceprotocol.md) — Defines a common set of properties and methods that are shared with all dispatch source types.
