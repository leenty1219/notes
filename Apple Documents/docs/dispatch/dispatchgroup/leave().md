---
title: "leave()"
path: /documentation/dispatch/dispatchgroup/leave()
url: https://developer.apple.com/documentation/dispatch/dispatchgroup/leave()
kind: method
module: Dispatch
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# leave()

*Instance Method*

Explicitly indicates that a block in the group finished executing.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func leave()
```

## Discussion

Calling this function decrements the current count of outstanding tasks in the group. Using this function (with [`enter()`](enter().md)) allows your application to properly manage the task reference count if it explicitly adds and removes tasks from the group by a means other than using the [`dispatch_group_async`](../dispatch_group_async.md) function.

A call to this function must balance a call to [`enter()`](enter().md). It is invalid to call it more times than [`enter()`](enter().md), which would result in a negative count.

## See Also

### Updating the Group Manually

- [`enter()`](enter().md) — Explicitly indicates that a block has entered the group.
