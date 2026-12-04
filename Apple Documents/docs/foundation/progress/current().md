---
title: "current()"
path: /documentation/foundation/progress/current()
url: https://developer.apple.com/documentation/foundation/progress/current()
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# current()

*Type Method*

Returns the progress instance, if any.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func current() -> Progress?
```

## Return Value

The progress instance for the current thread, if any.

## Discussion

If you invoke [`becomeCurrent(withPendingUnitCount:)`](becomecurrent(withpendingunitcount_)~c55b74.md) on the current thread, this method returns the progress instance.

Use this per-thread [`current()`](current().md) value to allow code that performs work to report useful progress even when it’s widely separated from the code that actually presents progress information to the user, and without requiring layers of intervening code to pass around an [`Progress`](../progress.md) instance.

To ensure that you report progress in known units of work, you typically work with a suboperation progress object that you create by calling [`discreteProgress(totalUnitCount:)`](discreteprogress(totalunitcount_)~67e45d.md).

## See Also

### Accessing the Current Progress Object

- [`becomeCurrent(withPendingUnitCount:)`](becomecurrent(withpendingunitcount_)~c55b74.md) — Sets the progress object as the current object of the current thread, and assigns the amount of work for the next suboperation progress object to perform.
- [`performAsCurrent(withPendingUnitCount:using:)`](performascurrent(withpendingunitcount_using_)~b6285f.md) — Retrieves the current thread’s progress object, executes the specified block, and increments the progress object by the specified units of work.
- [`resignCurrent()`](resigncurrent().md) — Restores the previous progress object to become the current progress object on the thread.
