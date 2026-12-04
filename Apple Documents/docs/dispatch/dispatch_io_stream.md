---
title: "DISPATCH_IO_STREAM"
path: /documentation/dispatch/dispatch_io_stream
url: https://developer.apple.com/documentation/dispatch/dispatch_io_stream
kind: var
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DISPATCH_IO_STREAM

*Global Variable*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var DISPATCH_IO_STREAM: Int32 { get }
```

## Discussion

The channel represents a linear stream of bytes. Read and write operations are performed serially in the order they were started. Operations always read or write data at the file pointer position that is current when the read or write begins. Read and write operations may be performed simultaneously on the same channel.

Offset values are ignored for channels of this type.

## See Also

### Initializing the Type

- [`DISPATCH_IO_RANDOM`](dispatch_io_random.md)
