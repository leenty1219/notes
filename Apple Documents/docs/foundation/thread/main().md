---
title: "main()"
path: /documentation/foundation/thread/main()
url: https://developer.apple.com/documentation/foundation/thread/main()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# main()

*Instance Method*

The main entry point routine for the thread.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func main()
```

## Discussion

The default implementation of this method takes the target and selector used to initialize the receiver and invokes the selector on the specified target. If you subclass `NSThread`, you can override this method and use it to implement the main body of your thread instead. If you do so, you do not need to invoke `super`.

You should never invoke this method directly. You should always start your thread by invoking the [`start()`](start().md) method.

## See Also

### Starting a Thread

- [`detachNewThreadSelector(_:toTarget:with:)`](detachnewthreadselector(__totarget_with_)~d0d341.md) — Detaches a new thread and uses the specified selector as the thread entry point.
- [`start()`](start().md) — Starts the receiver.
