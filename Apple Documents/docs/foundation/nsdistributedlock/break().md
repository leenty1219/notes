---
title: "break()"
path: /documentation/foundation/nsdistributedlock/break()
url: https://developer.apple.com/documentation/foundation/nsdistributedlock/break()
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# break()

*Instance Method*

Forces the lock to be relinquished.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func `break`()
```

## Discussion

This method always succeeds unless the lock has been damaged. If another process has already unlocked or broken the lock, this method has no effect. You should generally use [`unlock()`](unlock().md) rather than [`break()`](break().md) to relinquish a lock.

> **Warning**
>
>  Because `breakLock` can release another process’s lock, it should be used with great caution.

Even if you break a lock, there’s no guarantee that you will then be able to acquire the lock—another process might get it before your [`try()`](try().md) is invoked.

Raises an `NSGenericException` if the lock could not be removed.

## See Also

### Relinquishing a Lock

- [`unlock()`](unlock().md) — Relinquishes the receiver.
