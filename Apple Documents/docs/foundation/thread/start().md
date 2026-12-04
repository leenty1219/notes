---
title: "start()"
path: /documentation/foundation/thread/start()
url: https://developer.apple.com/documentation/foundation/thread/start()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# start()

*Instance Method*

Starts the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func start()
```

## Discussion

This method asynchronously spawns the new thread and invokes the receiver’s [`main()`](main().md) method on the new thread. The [`isExecuting`](isexecuting.md) property returns [`true`](../../swift/true.md) once the thread starts executing, which may occur after the [`start()`](start().md) method returns.

If you initialized the receiver with a target and selector, the default [`main()`](main().md) method invokes that selector automatically.

If this thread is the first thread detached in the application, this method posts the [`NSWillBecomeMultiThreaded`](../nsnotification/name-swift.struct/nswillbecomemultithreaded.md) with object `nil` to the default notification center.

## See Also

### Related Documentation

- [`init(target:selector:object:)`](init(target_selector_object_)~f7e50c.md) — Returns an `NSThread` object initialized with the given arguments.
- [`init()`](init().md) — Returns an initialized `NSThread` object.

### Starting a Thread

- [`detachNewThreadSelector(_:toTarget:with:)`](detachnewthreadselector(__totarget_with_)~d0d341.md) — Detaches a new thread and uses the specified selector as the thread entry point.
- [`main()`](main().md) — The main entry point routine for the thread.
