---
title: "CFMessagePortGetContext(_:_:)"
path: /documentation/corefoundation/cfmessageportgetcontext(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfmessageportgetcontext(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMessagePortGetContext(_:_:)

*Function*

Returns the context information for a CFMessagePort object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFMessagePortGetContext(_ ms: CFMessagePort!, _ context: UnsafeMutablePointer<CFMessagePortContext>!)
```

## Parameters

- `ms`: The message port to examine.
- `context`: A pointer to the structure into which the context information for `ms` is to be copied. The information being returned is usually the same information you passed to [`CFMessagePortCreateLocal(_:_:_:_:_:)`](cfmessageportcreatelocal(__________)~717105.md) when creating `ms`. However, if [`CFMessagePortCreateLocal(_:_:_:_:_:)`](cfmessageportcreatelocal(__________)~717105.md) returned a cached object instead of creating a new object, `context` is filled with information from the original message port instead of the information you passed to the function.

## Discussion

The context version number for message ports is currently `0`. Before calling this function, you need to initialize the `version` member of `context` to `0`.

## See Also

### Examining a Message Port

- [`CFMessagePortGetInvalidationCallBack(_:)`](cfmessageportgetinvalidationcallback(__)~acebad.md) — Returns the invalidation callback function for a CFMessagePort object.
- [`CFMessagePortGetName(_:)`](cfmessageportgetname(__)~d538b5.md) — Returns the name with which a CFMessagePort object is registered.
- [`CFMessagePortIsRemote(_:)`](cfmessageportisremote(__)~8c23df.md) — Returns a Boolean value that indicates whether a CFMessagePort object represents a remote port.
- [`CFMessagePortIsValid(_:)`](cfmessageportisvalid(__)~f619f9.md) — Returns a Boolean value that indicates whether a CFMessagePort object is valid and able to send or receive messages.
