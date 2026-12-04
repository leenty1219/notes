---
title: "CFRunLoopObserverInvalidate(_:)"
path: /documentation/corefoundation/cfrunloopobserverinvalidate(_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopobserverinvalidate(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopObserverInvalidate(_:)

*Function*

Invalidates a CFRunLoopObserver object, stopping it from ever firing again.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopObserverInvalidate(_ observer: CFRunLoopObserver!)
```

## Parameters

- `observer`: The run loop observer to invalidate.

## Discussion

Once invalidated, `observer` will never fire and call its callback function again. This function automatically removes `observer` from all run loop modes in which it had been added. The memory is not deallocated unless the run loop held the only reference to `observer`.

## See Also

### CFRunLoopObserver Miscellaneous Functions

- [`CFRunLoopObserverCreateWithHandler(_:_:_:_:_:)`](cfrunloopobservercreatewithhandler(__________)~49d6b3.md) — Creates a CFRunLoopObserver object with a block-based handler.
- [`CFRunLoopObserverCreate(_:_:_:_:_:_:)`](cfrunloopobservercreate(____________)~c996fb.md) — Creates a CFRunLoopObserver object with a function callback.
- [`CFRunLoopObserverDoesRepeat(_:)`](cfrunloopobserverdoesrepeat(__)~15bc46.md) — Returns a Boolean value that indicates whether a CFRunLoopObserver repeats.
- [`CFRunLoopObserverGetActivities(_:)`](cfrunloopobservergetactivities(__)~7684f4.md) — Returns the run loop stages during which an observer runs.
- [`CFRunLoopObserverGetContext(_:_:)`](cfrunloopobservergetcontext(____)~8fb49d.md) — Returns the context information for a CFRunLoopObserver object.
- [`CFRunLoopObserverGetOrder(_:)`](cfrunloopobservergetorder(__)~4d5c96.md) — Returns the ordering parameter for a CFRunLoopObserver object.
- [`CFRunLoopObserverGetTypeID()`](cfrunloopobservergettypeid().md) — Returns the type identifier for the CFRunLoopObserver opaque type.
- [`CFRunLoopObserverIsValid(_:)`](cfrunloopobserverisvalid(__)~609bae.md) — Returns a Boolean value that indicates whether a CFRunLoopObserver object is valid and able to fire.
