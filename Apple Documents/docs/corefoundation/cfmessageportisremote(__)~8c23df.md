---
title: "CFMessagePortIsRemote(_:)"
path: /documentation/corefoundation/cfmessageportisremote(_:)
url: https://developer.apple.com/documentation/corefoundation/cfmessageportisremote(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMessagePortIsRemote(_:)

*Function*

Returns a Boolean value that indicates whether a CFMessagePort object represents a remote port.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFMessagePortIsRemote(_ ms: CFMessagePort!) -> Bool
```

## Parameters

- `ms`: The message port to examine.

## Return Value

`true` if `ms` is a remote port, otherwise `false`.

## See Also

### Examining a Message Port

- [`CFMessagePortGetContext(_:_:)`](cfmessageportgetcontext(____)~8182f6.md) — Returns the context information for a CFMessagePort object.
- [`CFMessagePortGetInvalidationCallBack(_:)`](cfmessageportgetinvalidationcallback(__)~acebad.md) — Returns the invalidation callback function for a CFMessagePort object.
- [`CFMessagePortGetName(_:)`](cfmessageportgetname(__)~d538b5.md) — Returns the name with which a CFMessagePort object is registered.
- [`CFMessagePortIsValid(_:)`](cfmessageportisvalid(__)~f619f9.md) — Returns a Boolean value that indicates whether a CFMessagePort object is valid and able to send or receive messages.
