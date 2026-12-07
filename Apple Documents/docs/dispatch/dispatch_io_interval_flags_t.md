---
title: "dispatch_io_interval_flags_t"
path: /documentation/dispatch/dispatch_io_interval_flags_t
url: https://developer.apple.com/documentation/dispatch/dispatch_io_interval_flags_t
kind: typealias
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# dispatch_io_interval_flags_t

*Type Alias*

The desired delivery behavior for interval events.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
typedef unsigned long dispatch_io_interval_flags_t;
```

## Topics

### Channel Configuration Options

- [`DISPATCH_IO_STRICT_INTERVAL`](dispatch_io_strict_interval.md) — Enqueue handlers for a channel at strict intervals regardless of how much data has been read or written.

## See Also

### Managing the File Descriptor

- [`fileDescriptor`](dispatchio/filedescriptor.md) — Returns the file descriptor associated with the specified channel.
- [`dispatch_io_set_interval`](dispatch_io_set_interval.md) — Sets the interval (in nanoseconds) at which to invoke the I/O handlers for the channel.
- [`setLimit(lowWater:)`](dispatchio/setlimit(lowwater_)~a37bde.md) — Sets the minimum number of bytes to process before enqueueing a handler block.
- [`setLimit(highWater:)`](dispatchio/setlimit(highwater_)~97ba90.md) — Sets the maximum number of bytes to process before enqueueing a handler block.
