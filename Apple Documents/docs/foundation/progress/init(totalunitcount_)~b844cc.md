---
title: "init(totalUnitCount:)"
path: /documentation/foundation/progress/init(totalunitcount:)
url: https://developer.apple.com/documentation/foundation/progress/init(totalunitcount:)
kind: init
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(totalUnitCount:)

*Initializer*

Creates and returns a progress instance.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(totalUnitCount unitCount: Int64)
```

## Parameters

- `unitCount`: The total number of units of work to assign to the progress instance.

## Discussion

If a current progress object exists, the initializer uses it to set the value of the [`totalUnitCount`](totalunitcount.md) property.

In many cases, you can precede code that does a substantial amount of work with an invocation of this method, then repeatedly set the [`completedUnitCount`](completedunitcount.md) or [`isCancelled`](iscancelled.md) property in the loop that does the work.

You can invoke this method on one thread and then message the returned [`Progress`](../progress.md) on another thread. For example, you can capture the created progress instance in a block that you pass to [`dispatch_async`](../../dispatch/dispatch_async.md). In that block, you can invoke methods like [`becomeCurrent(withPendingUnitCount:)`](becomecurrent(withpendingunitcount_)~c55b74.md) or [`resignCurrent()`](resigncurrent().md), and set the [`completedUnitCount`](completedunitcount.md) or [`isCancelled`](iscancelled.md) properties as your app finishes its work.

## See Also

### Creating Progress Objects

- [`init(parent:userInfo:)`](init(parent_userinfo_)~9684ff.md) — Creates a new progress instance.
- [`discreteProgress(totalUnitCount:)`](discreteprogress(totalunitcount_)~67e45d.md) — Creates and returns a progress instance with the specified unit count that isn’t part of any existing progress tree.
- [`init(totalUnitCount:parent:pendingUnitCount:)`](init(totalunitcount_parent_pendingunitcount_)~cf5672.md) — Creates a progress instance for the specified progress object with a unit count that’s a portion of the containing object’s total unit count.
