---
title: "discreteProgress(totalUnitCount:)"
path: /documentation/foundation/progress/discreteprogress(totalunitcount:)
url: https://developer.apple.com/documentation/foundation/progress/discreteprogress(totalunitcount:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# discreteProgress(totalUnitCount:)

*Type Method*

Creates and returns a progress instance with the specified unit count that isn’t part of any existing progress tree.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func discreteProgress(totalUnitCount unitCount: Int64) -> Progress
```

## Parameters

- `unitCount`: The total number of units of work to assign to the progress instance.

## Return Value

A new progress instance with its containing progress object set to `nil.`

## Discussion

Use this method to create the top-level progress object that your custom classes return. The receiver of the returned progress object can add it to a progress tree using `Progress/addChild(_:withPendingUnitCount:)`.

You’re responsible for updating the progress count of the created progress object. You can invoke this method on one thread and then message the returned `NSProgress` on another thread. For example, you can capture the created progress instance in a block that you pass to [`dispatch_async`](../../dispatch/dispatch_async.md). In that block, you can invoke methods like [`becomeCurrent(withPendingUnitCount:)`](becomecurrent(withpendingunitcount_)~c55b74.md) or [`resignCurrent()`](resigncurrent().md), and set the [`completedUnitCount`](completedunitcount.md) or [`isCancelled`](iscancelled.md) properties as your app finishes its work.

## See Also

### Creating Progress Objects

- [`init(parent:userInfo:)`](init(parent_userinfo_)~9684ff.md) — Creates a new progress instance.
- [`init(totalUnitCount:)`](init(totalunitcount_)~b844cc.md) — Creates and returns a progress instance.
- [`init(totalUnitCount:parent:pendingUnitCount:)`](init(totalunitcount_parent_pendingunitcount_)~cf5672.md) — Creates a progress instance for the specified progress object with a unit count that’s a portion of the containing object’s total unit count.
