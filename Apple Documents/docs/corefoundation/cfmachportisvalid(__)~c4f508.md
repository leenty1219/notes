---
title: "CFMachPortIsValid(_:)"
path: /documentation/corefoundation/cfmachportisvalid(_:)
url: https://developer.apple.com/documentation/corefoundation/cfmachportisvalid(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMachPortIsValid(_:)

*Function*

Returns a Boolean value that indicates whether a CFMachPort object is valid and able to receive messages.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFMachPortIsValid(_ port: CFMachPort!) -> Bool
```

## Parameters

- `port`: The CFMachPort object to examine.

## Return Value

`true` if `port` can be used for communication, otherwise `false`.

## See Also

### Examining a CFMachPort Object

- [`CFMachPortGetContext(_:_:)`](cfmachportgetcontext(____)~632e39.md) — Returns the context information for a CFMachPort object.
- [`CFMachPortGetInvalidationCallBack(_:)`](cfmachportgetinvalidationcallback(__)~713d8f.md) — Returns the invalidation callback function for a CFMachPort object.
- [`CFMachPortGetPort(_:)`](cfmachportgetport(__)~8783e6.md) — Returns the native Mach port represented by a CFMachPort object.
