---
title: "CFRunLoopSourceSignal(_:)"
path: /documentation/corefoundation/cfrunloopsourcesignal(_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopsourcesignal(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopSourceSignal(_:)

*Function*

Signals a CFRunLoopSource object, marking it as ready to fire.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopSourceSignal(_ source: CFRunLoopSource!)
```

## Parameters

- `source`: The run loop source to signal.

## Discussion

This function has no effect on version 1 sources, which are automatically handled when Mach messages arrive for them. After signaling a version 0 source, you need to call [`CFRunLoopWakeUp(_:)`](cfrunloopwakeup(__)~8182ae.md) on one of the run loops in which the source is registered to get the source handled immediately.

## See Also

### CFRunLoopSource Miscellaneous Functions

- [`CFRunLoopSourceCreate(_:_:_:)`](cfrunloopsourcecreate(______)~2c2751.md) — Creates a CFRunLoopSource object.
- [`CFRunLoopSourceGetContext(_:_:)`](cfrunloopsourcegetcontext(____)~89ad17.md) — Returns the context information for a CFRunLoopSource object.
- [`CFRunLoopSourceGetOrder(_:)`](cfrunloopsourcegetorder(__)~3cbd1a.md) — Returns the ordering parameter for a CFRunLoopSource object.
- [`CFRunLoopSourceGetTypeID()`](cfrunloopsourcegettypeid().md) — Returns the type identifier of the CFRunLoopSource opaque type.
- [`CFRunLoopSourceInvalidate(_:)`](cfrunloopsourceinvalidate(__)~36eca4.md) — Invalidates a CFRunLoopSource object, stopping it from ever firing again.
- [`CFRunLoopSourceIsValid(_:)`](cfrunloopsourceisvalid(__)~a93c84.md) — Returns a Boolean value that indicates whether a CFRunLoopSource object is valid and able to fire.
