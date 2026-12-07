---
title: "dispatch_get_current_queue()"
path: /documentation/dispatch/dispatch_get_current_queue()
url: https://developer.apple.com/documentation/dispatch/dispatch_get_current_queue()
kind: func
module: Dispatch
platforms: "iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 4.0+ (deprecated 6.0), tvOS, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# dispatch_get_current_queue()

*Function*

Returns the queue on which the currently executing block is running.

**Availability:** iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 4.0+ (deprecated 6.0), tvOS, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func dispatch_get_current_queue() -> dispatch_queue_t
```

## Return Value

Returns the current queue.

## Discussion

This function is defined to never return `NULL`.

When called from outside of the context of a submitted block, this function returns the main queue if the call is executed from the main thread. If the call is made from any other thread, this function returns the default concurrent queue.

## See Also

### Functions

- [`dispatch_debugv(_:_:_:)`](dispatch_debugv(______)~e22390.md)
