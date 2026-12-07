---
title: "CFMessagePortSetName(_:_:)"
path: /documentation/corefoundation/cfmessageportsetname(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfmessageportsetname(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMessagePortSetName(_:_:)

*Function*

Sets the name of a local CFMessagePort object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFMessagePortSetName(_ ms: CFMessagePort!, _ newName: CFString!) -> Bool
```

## Parameters

- `ms`: The local message port to examine.
- `newName`: The new name for `ms`.

## Return Value

`true` if the name change succeeds, otherwise `false`.

## Discussion

Other threads and processes can connect to a named message port with [`CFMessagePortCreateRemote(_:_:)`](cfmessageportcreateremote(____)~f4bb14.md).

## See Also

### Configuring a CFMessagePort Object

- [`CFMessagePortCreateRunLoopSource(_:_:_:)`](cfmessageportcreaterunloopsource(______)~63c251.md) — Creates a CFRunLoopSource object for a CFMessagePort object.
- [`CFMessagePortSetInvalidationCallBack(_:_:)`](cfmessageportsetinvalidationcallback(____)~d1aba0.md) — Sets the callback function invoked when a CFMessagePort object is invalidated.
