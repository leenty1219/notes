---
title: "CFMessagePortIsValid(_:)"
path: /documentation/corefoundation/cfmessageportisvalid(_:)
url: https://developer.apple.com/documentation/corefoundation/cfmessageportisvalid(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMessagePortIsValid(_:)

*Function*

Returns a Boolean value that indicates whether a CFMessagePort object is valid and able to send or receive messages.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFMessagePortIsValid(_ ms: CFMessagePort!) -> Bool
```

## Parameters

- `ms`: The message port to examine.

## Return Value

`true` if `ms` can be used for communication, otherwise `false`.

## See Also

### Examining a Message Port

- [`CFMessagePortGetContext(_:_:)`](cfmessageportgetcontext(____)~8182f6.md) — Returns the context information for a CFMessagePort object.
- [`CFMessagePortGetInvalidationCallBack(_:)`](cfmessageportgetinvalidationcallback(__)~acebad.md) — Returns the invalidation callback function for a CFMessagePort object.
- [`CFMessagePortGetName(_:)`](cfmessageportgetname(__)~d538b5.md) — Returns the name with which a CFMessagePort object is registered.
- [`CFMessagePortIsRemote(_:)`](cfmessageportisremote(__)~8c23df.md) — Returns a Boolean value that indicates whether a CFMessagePort object represents a remote port.
