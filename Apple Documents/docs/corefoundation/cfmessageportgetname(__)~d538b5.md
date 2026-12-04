---
title: "CFMessagePortGetName(_:)"
path: /documentation/corefoundation/cfmessageportgetname(_:)
url: https://developer.apple.com/documentation/corefoundation/cfmessageportgetname(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMessagePortGetName(_:)

*Function*

Returns the name with which a CFMessagePort object is registered.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFMessagePortGetName(_ ms: CFMessagePort!) -> CFString!
```

## Parameters

- `ms`: The message port to examine.

## Return Value

The registered name of `ms`, `NULL` if unnamed. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### Examining a Message Port

- [`CFMessagePortGetContext(_:_:)`](cfmessageportgetcontext(____)~8182f6.md) — Returns the context information for a CFMessagePort object.
- [`CFMessagePortGetInvalidationCallBack(_:)`](cfmessageportgetinvalidationcallback(__)~acebad.md) — Returns the invalidation callback function for a CFMessagePort object.
- [`CFMessagePortIsRemote(_:)`](cfmessageportisremote(__)~8c23df.md) — Returns a Boolean value that indicates whether a CFMessagePort object represents a remote port.
- [`CFMessagePortIsValid(_:)`](cfmessageportisvalid(__)~f619f9.md) — Returns a Boolean value that indicates whether a CFMessagePort object is valid and able to send or receive messages.
