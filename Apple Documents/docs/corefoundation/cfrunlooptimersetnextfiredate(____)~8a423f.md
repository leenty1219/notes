---
title: "CFRunLoopTimerSetNextFireDate(_:_:)"
path: /documentation/corefoundation/cfrunlooptimersetnextfiredate(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunlooptimersetnextfiredate(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopTimerSetNextFireDate(_:_:)

*Function*

Sets the next firing date for a CFRunLoopTimer object .

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopTimerSetNextFireDate(_ timer: CFRunLoopTimer!, _ fireDate: CFAbsoluteTime)
```

## Parameters

- `timer`: The run loop timer to modify.
- `fireDate`: The new firing time for `timer`.

## Discussion

Resetting a timer’s next firing time is a relatively expensive operation and should not be done if it can be avoided; letting timers autorepeat is more efficient. In some cases, however, manually-adjusted, repeating timers are useful. For example, if you have an action that will be performed multiple times in the future, but at irregular time intervals, it would be very expensive to create, add to run loop modes, and then destroy a timer for each firing event. Instead, you can create a repeating timer with an initial firing time in the distant future (or the initial firing time) and a very large repeat interval—on the order of decades or more—and add it to all the necessary run loop modes. Then, when you know when the timer should fire next, you reset the firing time with [`CFRunLoopTimerSetNextFireDate(_:_:)`](cfrunlooptimersetnextfiredate(____)~8a423f.md), perhaps from the timer’s own callback function. This technique effectively produces a reusable, asynchronous timer.

## See Also

### CFRunLoopTimer Miscellaneous Functions

- [`CFRunLoopTimerCreateWithHandler(_:_:_:_:_:_:)`](cfrunlooptimercreatewithhandler(____________)~85c03c.md) — Creates a new CFRunLoopTimer object with a block-based handler.
- [`CFRunLoopTimerCreate(_:_:_:_:_:_:_:)`](cfrunlooptimercreate(______________)~79a8c4.md) — Creates a new CFRunLoopTimer object with a function callback.
- [`CFRunLoopTimerDoesRepeat(_:)`](cfrunlooptimerdoesrepeat(__)~af89c9.md) — Returns a Boolean value that indicates whether a CFRunLoopTimer object repeats.
- [`CFRunLoopTimerGetContext(_:_:)`](cfrunlooptimergetcontext(____)~55613f.md) — Returns the context information for a CFRunLoopTimer object.
- [`CFRunLoopTimerGetInterval(_:)`](cfrunlooptimergetinterval(__)~3f1c34.md) — Returns the firing interval of a repeating CFRunLoopTimer object.
- [`CFRunLoopTimerGetNextFireDate(_:)`](cfrunlooptimergetnextfiredate(__)~55fb23.md) — Returns the next firing time for a CFRunLoopTimer object.
- [`CFRunLoopTimerGetOrder(_:)`](cfrunlooptimergetorder(__)~3d1e90.md) — Returns the ordering parameter for a CFRunLoopTimer object.
- [`CFRunLoopTimerGetTypeID()`](cfrunlooptimergettypeid().md) — Returns the type identifier of the CFRunLoopTimer opaque type.
- [`CFRunLoopTimerInvalidate(_:)`](cfrunlooptimerinvalidate(__)~fd89a5.md) — Invalidates a CFRunLoopTimer object, stopping it from ever firing again.
- [`CFRunLoopTimerIsValid(_:)`](cfrunlooptimerisvalid(__)~5dbbb0.md) — Returns a Boolean value that indicates whether a CFRunLoopTimer object is valid and able to fire.
