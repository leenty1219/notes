---
title: "tryLock()"
path: /documentation/coredata/nsmanagedobjectcontext/trylock()
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/trylock()
kind: method
module: Core Data
platforms: "iOS 3.0+ (deprecated 8.0), iPadOS 3.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10), visionOS 1.0+ (deprecated 1.0)"
---

# tryLock()

*Instance Method*

Attempts to acquire a lock.

**Availability:** iOS 3.0+ (deprecated 8.0), iPadOS 3.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10), visionOS 1.0+ (deprecated 1.0)

```swift
func tryLock() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if a lock was acquired, [`false`](../../swift/false.md) otherwise.

## Discussion

This method returns immediately after the attempt to acquire a lock.

## See Also

### Deprecated instance methods

- [`init(concurrencyType:)`](init(concurrencytype_)~a5e6b9.md) — Creates a context that uses the specified concurrency type. *(deprecated)*
- [`init()`](init().md) *(deprecated)*
- [`lock()`](lock().md) — Attempts to acquire a lock on the context. *(deprecated)*
- [`unlock()`](unlock().md) — Relinquishes a previously acquired lock. *(deprecated)*
