---
title: "CFPlugInFindFactoriesForPlugInType(_:)"
path: /documentation/corefoundation/cfpluginfindfactoriesforplugintype(_:)
url: https://developer.apple.com/documentation/corefoundation/cfpluginfindfactoriesforplugintype(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPlugInFindFactoriesForPlugInType(_:)

*Function*

Searches all registered plug-ins for factory functions capable of creating an instance of the given type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPlugInFindFactoriesForPlugInType(_ typeUUID: CFUUID!) -> CFArray!
```

## Parameters

- `typeUUID`: A UUID type.

## Return Value

An array of UUIDs for factory functions capable of creating an instance of the given type.

## See Also

### CFPlugIn Miscellaneous Functions

- [`CFPlugInAddInstanceForFactory(_:)`](cfpluginaddinstanceforfactory(__)~95e2c2.md) — Registers a new instance of a type with `CFPlugIn`.
- [`CFPlugInFindFactoriesForPlugInTypeInPlugIn(_:_:)`](cfpluginfindfactoriesforplugintypeinplugin(____)~2bf68f.md) — Searches the given plug-in for factory functions capable of creating an instance of the given type.
- [`CFPlugInGetBundle(_:)`](cfplugingetbundle(__)~35ecda.md) — Returns a plug-in’s bundle.
- [`CFPlugInGetTypeID()`](cfplugingettypeid().md) — Returns the type identifier for the `CFPlugIn` opaque type.
- [`CFPlugInIsLoadOnDemand(_:)`](cfpluginisloadondemand(__)~0a4f94.md) — Determines whether or not a plug-in is loaded on demand.
- [`CFPlugInRemoveInstanceForFactory(_:)`](cfpluginremoveinstanceforfactory(__)~57862f.md) — Unregisters an instance of a type with `CFPlugIn`.
- [`CFPlugInSetLoadOnDemand(_:_:)`](cfpluginsetloadondemand(____)~3b1fcd.md) — Enables or disables load on demand for plug-ins that do dynamic registration (only when a client requests an instance of a supported type).
