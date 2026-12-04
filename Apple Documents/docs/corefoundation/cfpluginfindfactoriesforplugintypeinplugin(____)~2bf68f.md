---
title: "CFPlugInFindFactoriesForPlugInTypeInPlugIn(_:_:)"
path: /documentation/corefoundation/cfpluginfindfactoriesforplugintypeinplugin(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpluginfindfactoriesforplugintypeinplugin(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPlugInFindFactoriesForPlugInTypeInPlugIn(_:_:)

*Function*

Searches the given plug-in for factory functions capable of creating an instance of the given type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPlugInFindFactoriesForPlugInTypeInPlugIn(_ typeUUID: CFUUID!, _ plugIn: CFPlugIn!) -> CFArray!
```

## Parameters

- `typeUUID`: A UUID type.
- `plugIn`: The plug-in to search.

## Return Value

An array of UUIDs for factory functions capable of creating an instance of the given type.

## See Also

### CFPlugIn Miscellaneous Functions

- [`CFPlugInAddInstanceForFactory(_:)`](cfpluginaddinstanceforfactory(__)~95e2c2.md) — Registers a new instance of a type with `CFPlugIn`.
- [`CFPlugInFindFactoriesForPlugInType(_:)`](cfpluginfindfactoriesforplugintype(__)~dd27c9.md) — Searches all registered plug-ins for factory functions capable of creating an instance of the given type.
- [`CFPlugInGetBundle(_:)`](cfplugingetbundle(__)~35ecda.md) — Returns a plug-in’s bundle.
- [`CFPlugInGetTypeID()`](cfplugingettypeid().md) — Returns the type identifier for the `CFPlugIn` opaque type.
- [`CFPlugInIsLoadOnDemand(_:)`](cfpluginisloadondemand(__)~0a4f94.md) — Determines whether or not a plug-in is loaded on demand.
- [`CFPlugInRemoveInstanceForFactory(_:)`](cfpluginremoveinstanceforfactory(__)~57862f.md) — Unregisters an instance of a type with `CFPlugIn`.
- [`CFPlugInSetLoadOnDemand(_:_:)`](cfpluginsetloadondemand(____)~3b1fcd.md) — Enables or disables load on demand for plug-ins that do dynamic registration (only when a client requests an instance of a supported type).
