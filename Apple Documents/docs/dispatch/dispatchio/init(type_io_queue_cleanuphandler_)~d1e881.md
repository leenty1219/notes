---
title: "init(type:io:queue:cleanupHandler:)"
path: /documentation/dispatch/dispatchio/init(type:io:queue:cleanuphandler:)
url: https://developer.apple.com/documentation/dispatch/dispatchio/init(type:io:queue:cleanuphandler:)
kind: init
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# init(type:io:queue:cleanupHandler:)

*Initializer*

Creates a new I/O channel from an existing I/O channel.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
convenience init(type: DispatchIO.StreamType, io: DispatchIO, queue: DispatchQueue, cleanupHandler: @escaping (Int32) -> Void)
```

## Parameters

- `type`: The access semantics for the channel. For a list of possible values, see [`DispatchIO.StreamType`](streamtype.md).
- `io`: An existing channel.
- `queue`: The dispatch queue on which to perform work.
- `cleanupHandler`: The handler to execute once the channel is closed. This block has no return value and takes the following parameter:

  - **error**: An `errno` condition if creating or opening the channel failed; otherwise, the value is `0`.

## See Also

### Creating a Dispatch I/O Object

- [`init(type:fileDescriptor:queue:cleanupHandler:)`](init(type_filedescriptor_queue_cleanuphandler_)~df1a11.md) — Creates a new I/O channel that accesses the specified file descriptor.
- [`init(type:path:oflag:mode:queue:cleanupHandler:)`](init(type_path_oflag_mode_queue_cleanuphandler_)-50rb0~05f2d3.md) — Creates a new I/O channel that accesses the file at the specified path, potentially creating that file in the process.
- [`DispatchIO.StreamType`](streamtype.md) — The semantics for accessing the contents of a file descriptor.
