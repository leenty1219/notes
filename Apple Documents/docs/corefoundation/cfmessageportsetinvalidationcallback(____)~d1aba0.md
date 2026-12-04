---
title: "CFMessagePortSetInvalidationCallBack(_:_:)"
path: /documentation/corefoundation/cfmessageportsetinvalidationcallback(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfmessageportsetinvalidationcallback(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMessagePortSetInvalidationCallBack(_:_:)

*Function*

Sets the callback function invoked when a CFMessagePort object is invalidated.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFMessagePortSetInvalidationCallBack(_ ms: CFMessagePort!, _ callout: CFMessagePortInvalidationCallBack!)
```

## Parameters

- `ms`: The message port to examine.
- `callout`: The callback function to invoke when `ms` is invalidated. Pass `NULL` to remove a callback.

## Discussion

If `ms` is already invalid, `callout` is invoked immediately.

## See Also

### Configuring a CFMessagePort Object

- [`CFMessagePortCreateRunLoopSource(_:_:_:)`](cfmessageportcreaterunloopsource(______)~63c251.md) — Creates a CFRunLoopSource object for a CFMessagePort object.
- [`CFMessagePortSetName(_:_:)`](cfmessageportsetname(____)~d96893.md) — Sets the name of a local CFMessagePort object.
