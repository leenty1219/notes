---
title: "CFMachPortGetContext(_:_:)"
path: /documentation/corefoundation/cfmachportgetcontext(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfmachportgetcontext(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMachPortGetContext(_:_:)

*Function*

Returns the context information for a CFMachPort object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFMachPortGetContext(_ port: CFMachPort!, _ context: UnsafeMutablePointer<CFMachPortContext>!)
```

## Parameters

- `port`: The CFMachPort object to examine.
- `context`: A pointer to the structure into which the context information for `port` is to be copied. The information being returned is usually the same information you passed to [`CFMachPortCreate(_:_:_:_:)`](cfmachportcreate(________)~a4e7ba.md) or [`CFMachPortCreateWithPort(_:_:_:_:_:)`](cfmachportcreatewithport(__________)~64aa66.md) when creating `port`. However, if [`CFMachPortCreateWithPort(_:_:_:_:_:)`](cfmachportcreatewithport(__________)~64aa66.md) returned a cached CFMachPort object instead of creating a new object, `context` is filled with information from the original CFMachPort object instead of the information you passed to the function.

## Discussion

The context version number for CFMachPort objects is currently `0`. Before calling this function, you need to initialize the `version` member of `context` to `0`.

## See Also

### Examining a CFMachPort Object

- [`CFMachPortGetInvalidationCallBack(_:)`](cfmachportgetinvalidationcallback(__)~713d8f.md) — Returns the invalidation callback function for a CFMachPort object.
- [`CFMachPortGetPort(_:)`](cfmachportgetport(__)~8783e6.md) — Returns the native Mach port represented by a CFMachPort object.
- [`CFMachPortIsValid(_:)`](cfmachportisvalid(__)~c4f508.md) — Returns a Boolean value that indicates whether a CFMachPort object is valid and able to receive messages.
