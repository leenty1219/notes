---
title: "CFMachPortGetPort(_:)"
path: /documentation/corefoundation/cfmachportgetport(_:)
url: https://developer.apple.com/documentation/corefoundation/cfmachportgetport(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMachPortGetPort(_:)

*Function*

Returns the native Mach port represented by a CFMachPort object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFMachPortGetPort(_ port: CFMachPort!) -> mach_port_t
```

## Parameters

- `port`: The CFMachPort object to examine.

## Return Value

The native Mach port represented by `port`.

## See Also

### Examining a CFMachPort Object

- [`CFMachPortGetContext(_:_:)`](cfmachportgetcontext(____)~632e39.md) — Returns the context information for a CFMachPort object.
- [`CFMachPortGetInvalidationCallBack(_:)`](cfmachportgetinvalidationcallback(__)~713d8f.md) — Returns the invalidation callback function for a CFMachPort object.
- [`CFMachPortIsValid(_:)`](cfmachportisvalid(__)~c4f508.md) — Returns a Boolean value that indicates whether a CFMachPort object is valid and able to receive messages.
