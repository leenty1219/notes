---
title: "DispatchData.Deallocator.custom(_:_:)"
path: /documentation/dispatch/dispatchdata/deallocator/custom(_:_:)
url: https://developer.apple.com/documentation/dispatch/dispatchdata/deallocator/custom(_:_:)
kind: case
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchData.Deallocator.custom(_:_:)

*Case*

Use a custom deallocator.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
@preconcurrency case custom(DispatchQueue?, @Sendable () -> Void)
```

## See Also

### Deallocators

- [`DispatchData.Deallocator.free`](free.md) — Use `free` to deallocate memory.
- [`DispatchData.Deallocator.unmap`](unmap.md) — Use `munmap` to deallocate memory.
