---
title: "Data.Deallocator.custom(_:)"
path: /documentation/foundation/data/deallocator/custom(_:)
url: https://developer.apple.com/documentation/foundation/data/deallocator/custom(_:)
kind: case
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Data.Deallocator.custom(_:)

*Case*

A custom deallocator.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case custom((UnsafeMutableRawPointer, Int) -> Void)
```

## See Also

### Enumeration Cases

- [`Data.Deallocator.free`](free.md) — Use `free`.
- [`Data.Deallocator.none`](none.md) — Do nothing upon deallocation.
- [`Data.Deallocator.unmap`](unmap.md) — Use `munmap`.
- [`Data.Deallocator.virtualMemory`](virtualmemory.md)
