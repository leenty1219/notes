---
title: "resignCurrent()"
path: /documentation/foundation/progress/resigncurrent()
url: https://developer.apple.com/documentation/foundation/progress/resigncurrent()
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# resignCurrent()

*Instance Method*

Restores the previous progress object to become the current progress object on the thread.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func resignCurrent()
```

## Discussion

This method restores the current progress object to what it was before invoking [`becomeCurrent(withPendingUnitCount:)`](becomecurrent(withpendingunitcount_)~c55b74.md).

Use this method after building your tree of progress objects, as [Reporting Progress for Multiple Operations](../progress.md#Reporting-Progress-for-Multiple-Operations) describes.

## See Also

### Accessing the Current Progress Object

- [`current()`](current().md) — Returns the progress instance, if any.
- [`becomeCurrent(withPendingUnitCount:)`](becomecurrent(withpendingunitcount_)~c55b74.md) — Sets the progress object as the current object of the current thread, and assigns the amount of work for the next suboperation progress object to perform.
- [`performAsCurrent(withPendingUnitCount:using:)`](performascurrent(withpendingunitcount_using_)~b6285f.md) — Retrieves the current thread’s progress object, executes the specified block, and increments the progress object by the specified units of work.
