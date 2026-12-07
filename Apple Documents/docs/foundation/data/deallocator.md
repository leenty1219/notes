---
title: "Data.Deallocator"
path: /documentation/foundation/data/deallocator
url: https://developer.apple.com/documentation/foundation/data/deallocator
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Data.Deallocator

*Enumeration*

A deallocator you use to customize how the backing store is deallocated for data created with the no-copy initializer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum Deallocator
```

## Topics

### Enumeration Cases

- [`Data.Deallocator.custom(_:)`](deallocator/custom(__)~a275fd.md) — A custom deallocator.
- [`Data.Deallocator.free`](deallocator/free.md) — Use `free`.
- [`Data.Deallocator.none`](deallocator/none.md) — Do nothing upon deallocation.
- [`Data.Deallocator.unmap`](deallocator/unmap.md) — Use `munmap`.
- [`Data.Deallocator.virtualMemory`](deallocator/virtualmemory.md)

## See Also

### Creating Data from Raw Memory

- [`init(bytes:count:)`](init(bytes_count_)~64465d.md) — Creates data with copied memory content.
- [`init(buffer:)`](init(buffer_)-75sng~9f9dbe.md) — Creates a data buffer with copied memory content using a buffer pointer.
- [`init(buffer:)`](init(buffer_)-6xgv4~c02a8d.md) — Creates a data buffer with copied memory content using a mutable buffer pointer.
- [`init(bytesNoCopy:count:deallocator:)`](init(bytesnocopy_count_deallocator_)~9ef26e.md) — Creates a data buffer with memory content without copying the bytes.
