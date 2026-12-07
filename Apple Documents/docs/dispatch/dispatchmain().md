---
title: "dispatchMain()"
path: /documentation/dispatch/dispatchmain()
url: https://developer.apple.com/documentation/dispatch/dispatchmain()
kind: func
module: Dispatch
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# dispatchMain()

*Function*

Executes blocks submitted to the main queue.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func dispatchMain() -> Never
```

## Discussion

This function “parks” the main thread and waits for blocks to be submitted to the main queue. Applications that call [`UIApplicationMain(_:_:_:_:)`](../uikit/uiapplicationmain(________)-1yub7~a5c0c0.md) (iOS), [`NSApplicationMain(_:_:)`](../appkit/nsapplicationmain(____)~15b76d.md) (macOS), or [`CFRunLoopRun()`](../corefoundation/cfrunlooprun().md) on the main thread must not call [`dispatchMain()`](dispatchmain().md).

This function never returns.
