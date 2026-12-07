---
title: "suspend()"
path: /documentation/dispatch/dispatchobject/suspend()
url: https://developer.apple.com/documentation/dispatch/dispatchobject/suspend()
kind: method
module: Dispatch
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# suspend()

*Instance Method*

Suspends the invocation of block objects on a dispatch object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func suspend()
```

## Discussion

By suspending a dispatch object, your application can temporarily prevent the execution of any blocks associated with that object. The suspension occurs after completion of any blocks running at the time of the call. Calling this function increments the suspension count of the object, and calling [`resume()`](resume().md) decrements it. While the count is greater than zero, the object remains suspended, so you must balance each [`suspend()`](suspend().md) call with a matching [`resume()`](resume().md) call.

Any blocks submitted to a dispatch queue or events observed by a dispatch source are delivered once the object is resumed.

> **Important**
>
>  It is a programmer error to release an object that is currently suspended, because suspension implies that there is still work to be done. Therefore, always balance calls to this method with a corresponding call to [`resume()`](resume().md) before disposing of the object. The behavior when releasing the last reference to a dispatch object while it is in a suspended state is undefined.

## See Also

### Activating, Suspending, and Resuming

- [`activate()`](activate().md) — Activates the dispatch object.
- [`resume()`](resume().md) — Resumes the invocation of block objects on a dispatch object.
