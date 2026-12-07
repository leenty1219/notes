---
title: "tryLock(whenCondition:)"
path: /documentation/foundation/nsconditionlock/trylock(whencondition:)
url: https://developer.apple.com/documentation/foundation/nsconditionlock/trylock(whencondition:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# tryLock(whenCondition:)

*Instance Method*

Attempts to acquire a lock if the receiver’s condition is equal to the specified condition.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func tryLock(whenCondition condition: Int) -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the lock could be acquired, [`false`](../../swift/false.md) otherwise.

## Discussion

As part of its implementation, this method invokes [`lock(whenCondition:before:)`](lock(whencondition_before_)~3d3a85.md). This method returns immediately.

## See Also

### Acquiring and Releasing a Lock

- [`lock(before:)`](lock(before_)~9aa4d2.md) — Attempts to acquire a lock before a specified moment in time.
- [`lock(whenCondition:)`](lock(whencondition_)~ef47de.md) — Attempts to acquire a lock.
- [`lock(whenCondition:before:)`](lock(whencondition_before_)~3d3a85.md) — Attempts to acquire a lock before a specified moment in time.
- [`try()`](try().md) — Attempts to acquire a lock without regard to the receiver’s condition.
- [`unlock(withCondition:)`](unlock(withcondition_)~41607c.md) — Relinquishes the lock and sets the receiver’s condition.
