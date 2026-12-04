---
title: "unlock(withCondition:)"
path: /documentation/foundation/nsconditionlock/unlock(withcondition:)
url: https://developer.apple.com/documentation/foundation/nsconditionlock/unlock(withcondition:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# unlock(withCondition:)

*Instance Method*

Relinquishes the lock and sets the receiver’s condition.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func unlock(withCondition condition: Int)
```

## Parameters

- `condition`: The user-defined condition for the lock. The value of `condition` is user-defined; see the class description for more information.

## See Also

### Acquiring and Releasing a Lock

- [`lock(before:)`](lock(before_)~9aa4d2.md) — Attempts to acquire a lock before a specified moment in time.
- [`lock(whenCondition:)`](lock(whencondition_)~ef47de.md) — Attempts to acquire a lock.
- [`lock(whenCondition:before:)`](lock(whencondition_before_)~3d3a85.md) — Attempts to acquire a lock before a specified moment in time.
- [`try()`](try().md) — Attempts to acquire a lock without regard to the receiver’s condition.
- [`tryLock(whenCondition:)`](trylock(whencondition_)~606f74.md) — Attempts to acquire a lock if the receiver’s condition is equal to the specified condition.
