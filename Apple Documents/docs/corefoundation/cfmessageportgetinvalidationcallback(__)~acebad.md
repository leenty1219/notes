---
title: "CFMessagePortGetInvalidationCallBack(_:)"
path: /documentation/corefoundation/cfmessageportgetinvalidationcallback(_:)
url: https://developer.apple.com/documentation/corefoundation/cfmessageportgetinvalidationcallback(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMessagePortGetInvalidationCallBack(_:)

*Function*

Returns the invalidation callback function for a CFMessagePort object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFMessagePortGetInvalidationCallBack(_ ms: CFMessagePort!) -> CFMessagePortInvalidationCallBack!
```

## Parameters

- `ms`: The message port to examine.

## Return Value

The callback function invoked when `ms` is invalidated. `NULL` if no callback has been set with [`CFMessagePortSetInvalidationCallBack(_:_:)`](cfmessageportsetinvalidationcallback(____)~d1aba0.md).

## See Also

### Examining a Message Port

- [`CFMessagePortGetContext(_:_:)`](cfmessageportgetcontext(____)~8182f6.md) — Returns the context information for a CFMessagePort object.
- [`CFMessagePortGetName(_:)`](cfmessageportgetname(__)~d538b5.md) — Returns the name with which a CFMessagePort object is registered.
- [`CFMessagePortIsRemote(_:)`](cfmessageportisremote(__)~8c23df.md) — Returns a Boolean value that indicates whether a CFMessagePort object represents a remote port.
- [`CFMessagePortIsValid(_:)`](cfmessageportisvalid(__)~f619f9.md) — Returns a Boolean value that indicates whether a CFMessagePort object is valid and able to send or receive messages.
