---
title: "CFRunLoopObserverDoesRepeat(_:)"
path: /documentation/corefoundation/cfrunloopobserverdoesrepeat(_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopobserverdoesrepeat(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopObserverDoesRepeat(_:)

*Function*

Returns a Boolean value that indicates whether a CFRunLoopObserver repeats.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopObserverDoesRepeat(_ observer: CFRunLoopObserver!) -> Bool
```

## Parameters

- `observer`: The run loop observer to examine.

## Return Value

`true` if `observer` is processed during every pass through the run loop; `false` if `observer` is processed once and then is invalidated.

## See Also

### CFRunLoopObserver Miscellaneous Functions

- [`CFRunLoopObserverCreateWithHandler(_:_:_:_:_:)`](cfrunloopobservercreatewithhandler(__________)~49d6b3.md) — Creates a CFRunLoopObserver object with a block-based handler.
- [`CFRunLoopObserverCreate(_:_:_:_:_:_:)`](cfrunloopobservercreate(____________)~c996fb.md) — Creates a CFRunLoopObserver object with a function callback.
- [`CFRunLoopObserverGetActivities(_:)`](cfrunloopobservergetactivities(__)~7684f4.md) — Returns the run loop stages during which an observer runs.
- [`CFRunLoopObserverGetContext(_:_:)`](cfrunloopobservergetcontext(____)~8fb49d.md) — Returns the context information for a CFRunLoopObserver object.
- [`CFRunLoopObserverGetOrder(_:)`](cfrunloopobservergetorder(__)~4d5c96.md) — Returns the ordering parameter for a CFRunLoopObserver object.
- [`CFRunLoopObserverGetTypeID()`](cfrunloopobservergettypeid().md) — Returns the type identifier for the CFRunLoopObserver opaque type.
- [`CFRunLoopObserverInvalidate(_:)`](cfrunloopobserverinvalidate(__)~6f5ebc.md) — Invalidates a CFRunLoopObserver object, stopping it from ever firing again.
- [`CFRunLoopObserverIsValid(_:)`](cfrunloopobserverisvalid(__)~609bae.md) — Returns a Boolean value that indicates whether a CFRunLoopObserver object is valid and able to fire.
