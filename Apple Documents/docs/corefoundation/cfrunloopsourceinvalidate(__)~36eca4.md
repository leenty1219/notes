---
title: "CFRunLoopSourceInvalidate(_:)"
path: /documentation/corefoundation/cfrunloopsourceinvalidate(_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopsourceinvalidate(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopSourceInvalidate(_:)

*Function*

Invalidates a CFRunLoopSource object, stopping it from ever firing again.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopSourceInvalidate(_ source: CFRunLoopSource!)
```

## Parameters

- `source`: The run loop source to invalidate.

## Discussion

Once invalidated, `source` will never fire and call its perform callback function again. This function automatically removes `source` from all the run loop modes in which it was registered. If `source` is a version 0 source, this function calls its `cancel` callback function as it is removed from each run loop mode. The memory for `source` is not deallocated unless the run loop held the only reference to `source`.

## See Also

### CFRunLoopSource Miscellaneous Functions

- [`CFRunLoopSourceCreate(_:_:_:)`](cfrunloopsourcecreate(______)~2c2751.md) — Creates a CFRunLoopSource object.
- [`CFRunLoopSourceGetContext(_:_:)`](cfrunloopsourcegetcontext(____)~89ad17.md) — Returns the context information for a CFRunLoopSource object.
- [`CFRunLoopSourceGetOrder(_:)`](cfrunloopsourcegetorder(__)~3cbd1a.md) — Returns the ordering parameter for a CFRunLoopSource object.
- [`CFRunLoopSourceGetTypeID()`](cfrunloopsourcegettypeid().md) — Returns the type identifier of the CFRunLoopSource opaque type.
- [`CFRunLoopSourceIsValid(_:)`](cfrunloopsourceisvalid(__)~a93c84.md) — Returns a Boolean value that indicates whether a CFRunLoopSource object is valid and able to fire.
- [`CFRunLoopSourceSignal(_:)`](cfrunloopsourcesignal(__)~ad6544.md) — Signals a CFRunLoopSource object, marking it as ready to fire.
