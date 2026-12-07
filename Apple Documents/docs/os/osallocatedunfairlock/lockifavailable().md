---
title: "lockIfAvailable()"
path: /documentation/os/osallocatedunfairlock/lockifavailable()
url: https://developer.apple.com/documentation/os/osallocatedunfairlock/lockifavailable()
kind: method
module: os
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# lockIfAvailable()

*Instance Method*

Attempts to acquire a lock.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func lockIfAvailable() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if successful; otherwise, [`false`](../../swift/false.md).

## See Also

### Using locks

- [`lock()`](lock().md) — Acquires a lock.
- [`unlock()`](unlock().md) — Ends the lock.
