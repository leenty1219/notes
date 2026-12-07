---
title: "CFPlugInRegisterFactoryFunction(_:_:)"
path: /documentation/corefoundation/cfpluginregisterfactoryfunction(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpluginregisterfactoryfunction(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPlugInRegisterFactoryFunction(_:_:)

*Function*

Registers a factory function and its UUID with a `CFPlugIn` object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPlugInRegisterFactoryFunction(_ factoryUUID: CFUUID!, _ func: CFPlugInFactoryFunction!) -> Bool
```

## Parameters

- `factoryUUID`: The `CFUUID` object representing the factory function to register.
- `func`: The factory function pointer to register.

## Return Value

`true` if the factory function was successfully registered, otherwise `false`.

## Discussion

This function is used by a plug-in or host when performing dynamic registration.

## See Also

### Registration

- [`CFPlugInRegisterFactoryFunctionByName(_:_:_:)`](cfpluginregisterfactoryfunctionbyname(______)~015fa0.md) — Registers a factory function with a `CFPlugIn` object using the function’s name instead of its UUID.
- [`CFPlugInRegisterPlugInType(_:_:)`](cfpluginregisterplugintype(____)~8230b3.md) — Registers a type and its corresponding factory function with a `CFPlugIn` object.
- [`CFPlugInUnregisterFactory(_:)`](cfpluginunregisterfactory(__)~c75073.md) — Removes the given function from a plug-in’s list of registered factory functions.
- [`CFPlugInUnregisterPlugInType(_:_:)`](cfpluginunregisterplugintype(____)~89f75e.md) — Removes the given type from a plug-in’s list of registered types.
