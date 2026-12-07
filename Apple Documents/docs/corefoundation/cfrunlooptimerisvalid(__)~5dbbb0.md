---
title: "CFRunLoopTimerIsValid(_:)"
path: /documentation/corefoundation/cfrunlooptimerisvalid(_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunlooptimerisvalid(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopTimerIsValid(_:)

*Function*

Returns a Boolean value that indicates whether a CFRunLoopTimer object is valid and able to fire.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopTimerIsValid(_ timer: CFRunLoopTimer!) -> Bool
```

## Parameters

- `timer`: The run loop timer to examine.

## Return Value

`true` if `timer` is valid; otherwise `false`.

## Discussion

A non-repeating timer is automatically invalidated after it fires.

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
- [`CFRunLoopTimerSetNextFireDate(_:_:)`](cfrunlooptimersetnextfiredate(____)~8a423f.md) — Sets the next firing date for a CFRunLoopTimer object .
