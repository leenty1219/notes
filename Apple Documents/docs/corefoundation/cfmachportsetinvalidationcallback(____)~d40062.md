---
title: "CFMachPortSetInvalidationCallBack(_:_:)"
path: /documentation/corefoundation/cfmachportsetinvalidationcallback(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfmachportsetinvalidationcallback(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMachPortSetInvalidationCallBack(_:_:)

*Function*

Sets the callback function invoked when a CFMachPort object is invalidated.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFMachPortSetInvalidationCallBack(_ port: CFMachPort!, _ callout: CFMachPortInvalidationCallBack!)
```

## Parameters

- `port`: The CFMachPort object to modify.
- `callout`: The callback function to invoke when `port` is invalidated. Pass `NULL` to remove a callback.

## Discussion

If `port` is already invalid, `callout` is invoked immediately.

## See Also

### Configuring a CFMachPort Object

- [`CFMachPortInvalidate(_:)`](cfmachportinvalidate(__)~29f69d.md) — Invalidates a CFMachPort object, stopping it from receiving any more messages.
- [`CFMachPortCreateRunLoopSource(_:_:_:)`](cfmachportcreaterunloopsource(______)~449ee3.md) — Creates a CFRunLoopSource object for a CFMachPort object.
