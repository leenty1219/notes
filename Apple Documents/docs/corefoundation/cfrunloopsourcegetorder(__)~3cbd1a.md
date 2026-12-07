---
title: "CFRunLoopSourceGetOrder(_:)"
path: /documentation/corefoundation/cfrunloopsourcegetorder(_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopsourcegetorder(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopSourceGetOrder(_:)

*Function*

Returns the ordering parameter for a CFRunLoopSource object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopSourceGetOrder(_ source: CFRunLoopSource!) -> CFIndex
```

## Parameters

- `source`: The run loop source to examine.

## Return Value

The ordering parameter for `source`, which the run loop uses (for version 0 sources only) to determine the order in which sources are processed when multiple sources are firing.

## See Also

### CFRunLoopSource Miscellaneous Functions

- [`CFRunLoopSourceCreate(_:_:_:)`](cfrunloopsourcecreate(______)~2c2751.md) — Creates a CFRunLoopSource object.
- [`CFRunLoopSourceGetContext(_:_:)`](cfrunloopsourcegetcontext(____)~89ad17.md) — Returns the context information for a CFRunLoopSource object.
- [`CFRunLoopSourceGetTypeID()`](cfrunloopsourcegettypeid().md) — Returns the type identifier of the CFRunLoopSource opaque type.
- [`CFRunLoopSourceInvalidate(_:)`](cfrunloopsourceinvalidate(__)~36eca4.md) — Invalidates a CFRunLoopSource object, stopping it from ever firing again.
- [`CFRunLoopSourceIsValid(_:)`](cfrunloopsourceisvalid(__)~a93c84.md) — Returns a Boolean value that indicates whether a CFRunLoopSource object is valid and able to fire.
- [`CFRunLoopSourceSignal(_:)`](cfrunloopsourcesignal(__)~ad6544.md) — Signals a CFRunLoopSource object, marking it as ready to fire.
