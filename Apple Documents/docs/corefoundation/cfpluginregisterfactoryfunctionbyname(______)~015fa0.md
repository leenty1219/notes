---
title: "CFPlugInRegisterFactoryFunctionByName(_:_:_:)"
path: /documentation/corefoundation/cfpluginregisterfactoryfunctionbyname(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpluginregisterfactoryfunctionbyname(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPlugInRegisterFactoryFunctionByName(_:_:_:)

*Function*

Registers a factory function with a `CFPlugIn` object using the function’s name instead of its UUID.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPlugInRegisterFactoryFunctionByName(_ factoryUUID: CFUUID!, _ plugIn: CFPlugIn!, _ functionName: CFString!) -> Bool
```

## Parameters

- `factoryUUID`: The `CFUUID` object representing the factory function to register.
- `plugIn`: The plug-in containing `functionName`.
- `functionName`: The name of the factory function to register.

## Return Value

`true` if the factory function was successfully registered, otherwise `false`.

## Discussion

This function is used by a plug-in or host when performing dynamic registration.

## See Also

### Registration

- [`CFPlugInRegisterFactoryFunction(_:_:)`](cfpluginregisterfactoryfunction(____)~30a507.md) — Registers a factory function and its UUID with a `CFPlugIn` object.
- [`CFPlugInRegisterPlugInType(_:_:)`](cfpluginregisterplugintype(____)~8230b3.md) — Registers a type and its corresponding factory function with a `CFPlugIn` object.
- [`CFPlugInUnregisterFactory(_:)`](cfpluginunregisterfactory(__)~c75073.md) — Removes the given function from a plug-in’s list of registered factory functions.
- [`CFPlugInUnregisterPlugInType(_:_:)`](cfpluginunregisterplugintype(____)~89f75e.md) — Removes the given type from a plug-in’s list of registered types.
