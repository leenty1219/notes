---
title: "init(bytes:count:)"
path: /documentation/foundation/data/init(bytes:count:)
url: https://developer.apple.com/documentation/foundation/data/init(bytes:count:)
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(bytes:count:)

*Initializer*

Creates data with copied memory content.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(bytes: UnsafeRawPointer, count: Int)
```

## Parameters

- `bytes`: A pointer to the memory to copy.
- `count`: The number of bytes to copy.

## See Also

### Creating Populated Data

- [`init()`](init().md) — Creates an empty data buffer.
- [`init(buffer:)`](init(buffer_)-75sng~9f9dbe.md) — Creates a data buffer with copied memory content using a buffer pointer.
- [`init(buffer:)`](init(buffer_)-6xgv4~c02a8d.md) — Creates a data buffer with copied memory content using a mutable buffer pointer.
- [`init(bytesNoCopy:count:deallocator:)`](init(bytesnocopy_count_deallocator_)~9ef26e.md) — Creates a data buffer with memory content without copying the bytes.
- [`init(capacity:)`](init(capacity_)~5a10cc.md) — Creates an empty data buffer of a specified size.
- [`init(count:)`](init(count_)~18323c.md) — Creates a new data buffer with the specified count of zeroed bytes.
