---
title: "CFRunLoopObserverGetOrder(_:)"
path: /documentation/corefoundation/cfrunloopobservergetorder(_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopobservergetorder(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopObserverGetOrder(_:)

*Function*

Returns the ordering parameter for a CFRunLoopObserver object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopObserverGetOrder(_ observer: CFRunLoopObserver!) -> CFIndex
```

## Parameters

- `observer`: The run loop observer to examine.

## Return Value

The ordering parameter for `observer`. When multiple observers are scheduled in the same run loop mode and stage, this value determines the order (from small to large) in which the observers are called.

## See Also

### CFRunLoopObserver Miscellaneous Functions

- [`CFRunLoopObserverCreateWithHandler(_:_:_:_:_:)`](cfrunloopobservercreatewithhandler(__________)~49d6b3.md) — Creates a CFRunLoopObserver object with a block-based handler.
- [`CFRunLoopObserverCreate(_:_:_:_:_:_:)`](cfrunloopobservercreate(____________)~c996fb.md) — Creates a CFRunLoopObserver object with a function callback.
- [`CFRunLoopObserverDoesRepeat(_:)`](cfrunloopobserverdoesrepeat(__)~15bc46.md) — Returns a Boolean value that indicates whether a CFRunLoopObserver repeats.
- [`CFRunLoopObserverGetActivities(_:)`](cfrunloopobservergetactivities(__)~7684f4.md) — Returns the run loop stages during which an observer runs.
- [`CFRunLoopObserverGetContext(_:_:)`](cfrunloopobservergetcontext(____)~8fb49d.md) — Returns the context information for a CFRunLoopObserver object.
- [`CFRunLoopObserverGetTypeID()`](cfrunloopobservergettypeid().md) — Returns the type identifier for the CFRunLoopObserver opaque type.
- [`CFRunLoopObserverInvalidate(_:)`](cfrunloopobserverinvalidate(__)~6f5ebc.md) — Invalidates a CFRunLoopObserver object, stopping it from ever firing again.
- [`CFRunLoopObserverIsValid(_:)`](cfrunloopobserverisvalid(__)~609bae.md) — Returns a Boolean value that indicates whether a CFRunLoopObserver object is valid and able to fire.
