---
title: "CFPlugInUnregisterFactory(_:)"
path: /documentation/corefoundation/cfpluginunregisterfactory(_:)
url: https://developer.apple.com/documentation/corefoundation/cfpluginunregisterfactory(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPlugInUnregisterFactory(_:)

*Function*

Removes the given function from a plug-in’s list of registered factory functions.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPlugInUnregisterFactory(_ factoryUUID: CFUUID!) -> Bool
```

## Parameters

- `factoryUUID`: The `CFUUID` object representing the factory to unregister.

## Return Value

`true` if the factory function was successfully unregistered, otherwise `false`.

## Discussion

Used by a plug-in or host when performing dynamic registration.

## See Also

### Registration

- [`CFPlugInRegisterFactoryFunction(_:_:)`](cfpluginregisterfactoryfunction(____)~30a507.md) — Registers a factory function and its UUID with a `CFPlugIn` object.
- [`CFPlugInRegisterFactoryFunctionByName(_:_:_:)`](cfpluginregisterfactoryfunctionbyname(______)~015fa0.md) — Registers a factory function with a `CFPlugIn` object using the function’s name instead of its UUID.
- [`CFPlugInRegisterPlugInType(_:_:)`](cfpluginregisterplugintype(____)~8230b3.md) — Registers a type and its corresponding factory function with a `CFPlugIn` object.
- [`CFPlugInUnregisterPlugInType(_:_:)`](cfpluginunregisterplugintype(____)~89f75e.md) — Removes the given type from a plug-in’s list of registered types.
