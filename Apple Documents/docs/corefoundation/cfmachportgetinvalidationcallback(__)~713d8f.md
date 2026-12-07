---
title: "CFMachPortGetInvalidationCallBack(_:)"
path: /documentation/corefoundation/cfmachportgetinvalidationcallback(_:)
url: https://developer.apple.com/documentation/corefoundation/cfmachportgetinvalidationcallback(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMachPortGetInvalidationCallBack(_:)

*Function*

Returns the invalidation callback function for a CFMachPort object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFMachPortGetInvalidationCallBack(_ port: CFMachPort!) -> CFMachPortInvalidationCallBack!
```

## Parameters

- `port`: The CFMachPort object to examine.

## Return Value

The callback function invoked when `port` is invalidated. `NULL` if no callback has been set with [`CFMachPortSetInvalidationCallBack(_:_:)`](cfmachportsetinvalidationcallback(____)~d40062.md).

## See Also

### Examining a CFMachPort Object

- [`CFMachPortGetContext(_:_:)`](cfmachportgetcontext(____)~632e39.md) — Returns the context information for a CFMachPort object.
- [`CFMachPortGetPort(_:)`](cfmachportgetport(__)~8783e6.md) — Returns the native Mach port represented by a CFMachPort object.
- [`CFMachPortIsValid(_:)`](cfmachportisvalid(__)~c4f508.md) — Returns a Boolean value that indicates whether a CFMachPort object is valid and able to receive messages.
