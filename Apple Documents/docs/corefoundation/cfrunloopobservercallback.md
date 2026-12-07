---
title: "CFRunLoopObserverCallBack"
path: /documentation/corefoundation/cfrunloopobservercallback
url: https://developer.apple.com/documentation/corefoundation/cfrunloopobservercallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopObserverCallBack

*Type Alias*

Callback invoked when a CFRunLoopObserver object is fired.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFRunLoopObserverCallBack = (CFRunLoopObserver?, CFRunLoopActivity, UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `observer`: The run loop observer that is firing.
- `activity`: The current activity stage of the run loop.
- `info`: The `info` member of the [`CFRunLoopObserverContext`](cfrunloopobservercontext.md) structure that was used when creating the run loop observer.

## Discussion

You specify this callback when you create the run loop observer with [`CFRunLoopObserverCreate(_:_:_:_:_:_:)`](cfrunloopobservercreate(____________)~c996fb.md).
