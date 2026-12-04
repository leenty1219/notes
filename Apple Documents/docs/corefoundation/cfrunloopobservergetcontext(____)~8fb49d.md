---
title: "CFRunLoopObserverGetContext(_:_:)"
path: /documentation/corefoundation/cfrunloopobservergetcontext(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopobservergetcontext(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopObserverGetContext(_:_:)

*Function*

Returns the context information for a CFRunLoopObserver object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopObserverGetContext(_ observer: CFRunLoopObserver!, _ context: UnsafeMutablePointer<CFRunLoopObserverContext>!)
```

## Parameters

- `observer`: The run loop observer to examine.
- `context`: Upon return, contains the context information for `observer`. This is the same information passed to [`CFRunLoopObserverCreate(_:_:_:_:_:_:)`](cfrunloopobservercreate(____________)~c996fb.md) when creating `observer`.

## Discussion

The context version number for run loop observers is currently `0`. Before calling this function, you need to initialize the `version` member of `context` to `0`.

## See Also

### CFRunLoopObserver Miscellaneous Functions

- [`CFRunLoopObserverCreateWithHandler(_:_:_:_:_:)`](cfrunloopobservercreatewithhandler(__________)~49d6b3.md) — Creates a CFRunLoopObserver object with a block-based handler.
- [`CFRunLoopObserverCreate(_:_:_:_:_:_:)`](cfrunloopobservercreate(____________)~c996fb.md) — Creates a CFRunLoopObserver object with a function callback.
- [`CFRunLoopObserverDoesRepeat(_:)`](cfrunloopobserverdoesrepeat(__)~15bc46.md) — Returns a Boolean value that indicates whether a CFRunLoopObserver repeats.
- [`CFRunLoopObserverGetActivities(_:)`](cfrunloopobservergetactivities(__)~7684f4.md) — Returns the run loop stages during which an observer runs.
- [`CFRunLoopObserverGetOrder(_:)`](cfrunloopobservergetorder(__)~4d5c96.md) — Returns the ordering parameter for a CFRunLoopObserver object.
- [`CFRunLoopObserverGetTypeID()`](cfrunloopobservergettypeid().md) — Returns the type identifier for the CFRunLoopObserver opaque type.
- [`CFRunLoopObserverInvalidate(_:)`](cfrunloopobserverinvalidate(__)~6f5ebc.md) — Invalidates a CFRunLoopObserver object, stopping it from ever firing again.
- [`CFRunLoopObserverIsValid(_:)`](cfrunloopobserverisvalid(__)~609bae.md) — Returns a Boolean value that indicates whether a CFRunLoopObserver object is valid and able to fire.
