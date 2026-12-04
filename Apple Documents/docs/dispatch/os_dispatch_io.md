---
title: "OS_dispatch_io"
path: /documentation/dispatch/os_dispatch_io
url: https://developer.apple.com/documentation/dispatch/os_dispatch_io
kind: protocol
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# OS_dispatch_io

*Protocol*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
@protocol OS_dispatch_io <OS_dispatch_object>
```

## Relationships

### Inherits From

- [`OS_dispatch_object`](os_dispatch_object.md)

## See Also

### Creating a Dispatch I/O Object

- [`dispatch_io_create`](dispatch_io_create.md) — Creates a dispatch I/O channel and associates it with the specified file descriptor.
- [`dispatch_io_create_with_io`](dispatch_io_create_with_io.md) — Creates a new dispatch I/O channel from an existing channel.
- [`dispatch_io_create_with_path`](dispatch_io_create_with_path.md) — Creates a dispatch I/O channel with the associated path name.
- [`dispatch_io_t`](dispatch_io_t.md) — A dispatch I/O channel.
- [`dispatch_fd_t`](dispatch_fd_t.md) — A file descriptor used for I/O operations.
- [`dispatch_io_type_t`](dispatch_io_type_t.md) — The type of a dispatch I/O channel.
