---
title: "lock(whenCondition:)"
path: /documentation/foundation/nsconditionlock/lock(whencondition:)
url: https://developer.apple.com/documentation/foundation/nsconditionlock/lock(whencondition:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# lock(whenCondition:)

*Instance Method*

Attempts to acquire a lock.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func lock(whenCondition condition: Int)
```

## Parameters

- `condition`: The condition to match on.

## Discussion

The receiver’s condition must be equal to `condition` before the locking operation will succeed. This method blocks the thread’s execution until the lock can be acquired.

## See Also

### Acquiring and Releasing a Lock

- [`lock(before:)`](lock(before_)~9aa4d2.md) — Attempts to acquire a lock before a specified moment in time.
- [`lock(whenCondition:before:)`](lock(whencondition_before_)~3d3a85.md) — Attempts to acquire a lock before a specified moment in time.
- [`try()`](try().md) — Attempts to acquire a lock without regard to the receiver’s condition.
- [`tryLock(whenCondition:)`](trylock(whencondition_)~606f74.md) — Attempts to acquire a lock if the receiver’s condition is equal to the specified condition.
- [`unlock(withCondition:)`](unlock(withcondition_)~41607c.md) — Relinquishes the lock and sets the receiver’s condition.
