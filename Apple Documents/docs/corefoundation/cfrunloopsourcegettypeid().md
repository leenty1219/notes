---
title: "CFRunLoopSourceGetTypeID()"
path: /documentation/corefoundation/cfrunloopsourcegettypeid()
url: https://developer.apple.com/documentation/corefoundation/cfrunloopsourcegettypeid()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopSourceGetTypeID()

*Function*

Returns the type identifier of the CFRunLoopSource opaque type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopSourceGetTypeID() -> CFTypeID
```

## Return Value

The type identifier for the CFRunLoopSource opaque type.

## See Also

### CFRunLoopSource Miscellaneous Functions

- [`CFRunLoopSourceCreate(_:_:_:)`](cfrunloopsourcecreate(______)~2c2751.md) — Creates a CFRunLoopSource object.
- [`CFRunLoopSourceGetContext(_:_:)`](cfrunloopsourcegetcontext(____)~89ad17.md) — Returns the context information for a CFRunLoopSource object.
- [`CFRunLoopSourceGetOrder(_:)`](cfrunloopsourcegetorder(__)~3cbd1a.md) — Returns the ordering parameter for a CFRunLoopSource object.
- [`CFRunLoopSourceInvalidate(_:)`](cfrunloopsourceinvalidate(__)~36eca4.md) — Invalidates a CFRunLoopSource object, stopping it from ever firing again.
- [`CFRunLoopSourceIsValid(_:)`](cfrunloopsourceisvalid(__)~a93c84.md) — Returns a Boolean value that indicates whether a CFRunLoopSource object is valid and able to fire.
- [`CFRunLoopSourceSignal(_:)`](cfrunloopsourcesignal(__)~ad6544.md) — Signals a CFRunLoopSource object, marking it as ready to fire.
