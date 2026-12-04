---
title: "dispatch_io_close_flags_t"
path: /documentation/dispatch/dispatch_io_close_flags_t
url: https://developer.apple.com/documentation/dispatch/dispatch_io_close_flags_t
kind: typealias
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# dispatch_io_close_flags_t

*Type Alias*

Additional flags to use when closing an I/O channel.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
typedef unsigned long dispatch_io_close_flags_t;
```

## Topics

### Channel Closing Options

- [`DISPATCH_IO_STOP`](dispatch_io_stop.md) — Stop any in-progress read and write operations when closed.

## See Also

### Closing the File

- [`dispatch_io_close`](dispatch_io_close.md) — Closes the specified channel to new read and write operations.
