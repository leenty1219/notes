---
title: "CFPlugInRegisterPlugInType(_:_:)"
path: /documentation/corefoundation/cfpluginregisterplugintype(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpluginregisterplugintype(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPlugInRegisterPlugInType(_:_:)

*Function*

Registers a type and its corresponding factory function with a `CFPlugIn` object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPlugInRegisterPlugInType(_ factoryUUID: CFUUID!, _ typeUUID: CFUUID!) -> Bool
```

## Parameters

- `factoryUUID`: The `CFUUID` object representing the factory function that can create the type being registered.
- `typeUUID`: The UUID type to register.

## Return Value

`true` if the factory function was successfully registered, otherwise `false`.

## Discussion

This function is used by a plug-in or host when performing dynamic registration.

## See Also

### Registration

- [`CFPlugInRegisterFactoryFunction(_:_:)`](cfpluginregisterfactoryfunction(____)~30a507.md) — Registers a factory function and its UUID with a `CFPlugIn` object.
- [`CFPlugInRegisterFactoryFunctionByName(_:_:_:)`](cfpluginregisterfactoryfunctionbyname(______)~015fa0.md) — Registers a factory function with a `CFPlugIn` object using the function’s name instead of its UUID.
- [`CFPlugInUnregisterFactory(_:)`](cfpluginunregisterfactory(__)~c75073.md) — Removes the given function from a plug-in’s list of registered factory functions.
- [`CFPlugInUnregisterPlugInType(_:_:)`](cfpluginunregisterplugintype(____)~89f75e.md) — Removes the given type from a plug-in’s list of registered types.
