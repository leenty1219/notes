---
title: "performAsCurrentWithPendingUnitCount:usingBlock:"
path: /documentation/foundation/nsprogress/performascurrentwithpendingunitcount:usingblock:
url: https://developer.apple.com/documentation/foundation/nsprogress/performascurrentwithpendingunitcount:usingblock:
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# performAsCurrentWithPendingUnitCount:usingBlock:

*Instance Method*

Retrieves the current thread’s progress object, executes the specified block, and increments the progress object by the specified units of work.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```occ
- (void) performAsCurrentWithPendingUnitCount:(int64_t) unitCount usingBlock:(void (^)()) work;
```

## Discussion

Use this function as a convenience method to wrap an existing method or block to increment the current progress object. This function retrieves the current progress object, does the work you specify in the block. When the block is complete, this function increments the current progress object. This function is the same as calling [`becomeCurrent(withPendingUnitCount:)`](../progress/becomecurrent(withpendingunitcount_)~c55b74.md), doing the work you specify in the block, and calling [`resignCurrent()`](../progress/resigncurrent().md).

## See Also

### Accessing the Current Progress Object

- [`current()`](../progress/current().md) — Returns the progress instance, if any.
- [`becomeCurrent(withPendingUnitCount:)`](../progress/becomecurrent(withpendingunitcount_)~c55b74.md) — Sets the progress object as the current object of the current thread, and assigns the amount of work for the next suboperation progress object to perform.
- [`resignCurrent()`](../progress/resigncurrent().md) — Restores the previous progress object to become the current progress object on the thread.
