---
title: "unlock()"
path: /documentation/foundation/nsdistributedlock/unlock()
url: https://developer.apple.com/documentation/foundation/nsdistributedlock/unlock()
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# unlock()

*Instance Method*

Relinquishes the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func unlock()
```

## Discussion

You should generally use the [`unlock()`](unlock().md) method rather than [`break()`](break().md) to release a lock.

An `NSGenericException` is raised if the receiver doesn’t already exist.

## See Also

### Relinquishing a Lock

- [`break()`](break().md) — Forces the lock to be relinquished.
