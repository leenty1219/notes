---
title: "init(buffer:)"
path: /documentation/foundation/data/init(buffer:)-6xgv4
url: https://developer.apple.com/documentation/foundation/data/init(buffer:)-6xgv4
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(buffer:)

*Initializer*

Creates a data buffer with copied memory content using a mutable buffer pointer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init<SourceType>(buffer: UnsafeMutableBufferPointer<SourceType>)
```

## Parameters

- `buffer`: A buffer pointer to copy. The size is calculated from `SourceType` and `buffer.count`.

## See Also

### Creating Populated Data

- [`init()`](init().md) — Creates an empty data buffer.
- [`init(buffer:)`](init(buffer_)-75sng~9f9dbe.md) — Creates a data buffer with copied memory content using a buffer pointer.
- [`init(bytes:count:)`](init(bytes_count_)~64465d.md) — Creates data with copied memory content.
- [`init(bytesNoCopy:count:deallocator:)`](init(bytesnocopy_count_deallocator_)~9ef26e.md) — Creates a data buffer with memory content without copying the bytes.
- [`init(capacity:)`](init(capacity_)~5a10cc.md) — Creates an empty data buffer of a specified size.
- [`init(count:)`](init(count_)~18323c.md) — Creates a new data buffer with the specified count of zeroed bytes.
