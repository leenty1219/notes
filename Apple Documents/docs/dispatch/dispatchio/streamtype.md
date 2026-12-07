---
title: "DispatchIO.StreamType"
path: /documentation/dispatch/dispatchio/streamtype
url: https://developer.apple.com/documentation/dispatch/dispatchio/streamtype
kind: enum
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchIO.StreamType

*Enumeration*

The semantics for accessing the contents of a file descriptor.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum StreamType
```

## Topics

### Stream Types

- [`DispatchIO.StreamType.stream`](streamtype/stream.md) — Access content sequentially, in a stream.
- [`DispatchIO.StreamType.random`](streamtype/random.md) — Access content randomly.

### Initializing the Type

- [`DISPATCH_IO_RANDOM`](../dispatch_io_random.md)
- [`DISPATCH_IO_STREAM`](../dispatch_io_stream.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a Dispatch I/O Object

- [`init(type:fileDescriptor:queue:cleanupHandler:)`](init(type_filedescriptor_queue_cleanuphandler_)~df1a11.md) — Creates a new I/O channel that accesses the specified file descriptor.
- [`init(type:path:oflag:mode:queue:cleanupHandler:)`](init(type_path_oflag_mode_queue_cleanuphandler_)-50rb0~05f2d3.md) — Creates a new I/O channel that accesses the file at the specified path, potentially creating that file in the process.
- [`init(type:io:queue:cleanupHandler:)`](init(type_io_queue_cleanuphandler_)~d1e881.md) — Creates a new I/O channel from an existing I/O channel.
