---
title: "CFPlugIn"
path: /documentation/corefoundation/cfplugin
url: https://developer.apple.com/documentation/corefoundation/cfplugin
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPlugIn

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFPlugIn
```

## Overview

`CFPlugIn` provides a standard architecture for application extensions. With `CFPlugIn`, you can design your application as a host framework that uses a set of executable code modules called plug-ins to provide certain well-defined areas of functionality. This approach allows third-party developers to add features to your application without requiring access to your source code. You can also bundle together plug-ins for multiple platforms and let `CFPlugIn` transparently load the appropriate plug-in at runtime. You can use `CFPlugIn` to add plug-in capability to, or write a plug-in for, your application.

## Topics

### Creating Plug-ins

- [`CFPlugInCreate(_:_:)`](cfplugincreate(____)~224b1c.md) — Creates a CFPlugIn given its URL.
- [`CFPlugInInstanceCreate(_:_:_:)`](cfplugininstancecreate(______)~2935a2.md) — Creates a `CFPlugIn` instance of a given type using a given factory.

### Registration

- [`CFPlugInRegisterFactoryFunction(_:_:)`](cfpluginregisterfactoryfunction(____)~30a507.md) — Registers a factory function and its UUID with a `CFPlugIn` object.
- [`CFPlugInRegisterFactoryFunctionByName(_:_:_:)`](cfpluginregisterfactoryfunctionbyname(______)~015fa0.md) — Registers a factory function with a `CFPlugIn` object using the function’s name instead of its UUID.
- [`CFPlugInRegisterPlugInType(_:_:)`](cfpluginregisterplugintype(____)~8230b3.md) — Registers a type and its corresponding factory function with a `CFPlugIn` object.
- [`CFPlugInUnregisterFactory(_:)`](cfpluginunregisterfactory(__)~c75073.md) — Removes the given function from a plug-in’s list of registered factory functions.
- [`CFPlugInUnregisterPlugInType(_:_:)`](cfpluginunregisterplugintype(____)~89f75e.md) — Removes the given type from a plug-in’s list of registered types.

### CFPlugIn Miscellaneous Functions

- [`CFPlugInAddInstanceForFactory(_:)`](cfpluginaddinstanceforfactory(__)~95e2c2.md) — Registers a new instance of a type with `CFPlugIn`.
- [`CFPlugInFindFactoriesForPlugInType(_:)`](cfpluginfindfactoriesforplugintype(__)~dd27c9.md) — Searches all registered plug-ins for factory functions capable of creating an instance of the given type.
- [`CFPlugInFindFactoriesForPlugInTypeInPlugIn(_:_:)`](cfpluginfindfactoriesforplugintypeinplugin(____)~2bf68f.md) — Searches the given plug-in for factory functions capable of creating an instance of the given type.
- [`CFPlugInGetBundle(_:)`](cfplugingetbundle(__)~35ecda.md) — Returns a plug-in’s bundle.
- [`CFPlugInGetTypeID()`](cfplugingettypeid().md) — Returns the type identifier for the `CFPlugIn` opaque type.
- [`CFPlugInIsLoadOnDemand(_:)`](cfpluginisloadondemand(__)~0a4f94.md) — Determines whether or not a plug-in is loaded on demand.
- [`CFPlugInRemoveInstanceForFactory(_:)`](cfpluginremoveinstanceforfactory(__)~57862f.md) — Unregisters an instance of a type with `CFPlugIn`.
- [`CFPlugInSetLoadOnDemand(_:_:)`](cfpluginsetloadondemand(____)~3b1fcd.md) — Enables or disables load on demand for plug-ins that do dynamic registration (only when a client requests an instance of a supported type).

### Callbacks

- [`CFPlugInDynamicRegisterFunction`](cfplugindynamicregisterfunction.md) — A callback which provides a plug-in the opportunity to dynamically register its types with a host.
- [`CFPlugInFactoryFunction`](cfpluginfactoryfunction.md) — Callback function that a plug-in author must implement to create a plug-in instance.
- [`CFPlugInUnloadFunction`](cfpluginunloadfunction.md) — Callback function that is called, if present, just before a plug-in’s code is unloaded.

### Constants

- [Information Property List Keys](cfplugin-information-property-list-keys.md) — A plug-in’s information property list can contain these keys used for registering types, factories, and interfaces.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Opaque Types

- [`CFAllocator`](cfallocator.md)
- [`CFArray`](cfarray.md)
- [`CFAttributedString`](cfattributedstring.md)
- [`CFBag`](cfbag.md)
- [`CFBinaryHeap`](cfbinaryheap.md)
- [`CFBitVector`](cfbitvector.md)
- [`CFBoolean`](cfboolean.md)
- [`CFBundle`](cfbundle.md)
- [`CFCalendar`](cfcalendar.md)
- [`CFCharacterSet`](cfcharacterset.md)
- [`CFData`](cfdata.md)
- [`CFDate`](cfdate.md)
- [`CFDateFormatter`](cfdateformatter.md)
- [`CFDictionary`](cfdictionary.md)
- [`CFError`](cferror.md)
