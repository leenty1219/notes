---
title: "CFPlugInRemoveInstanceForFactory(_:)"
path: /documentation/corefoundation/cfpluginremoveinstanceforfactory(_:)
url: https://developer.apple.com/documentation/corefoundation/cfpluginremoveinstanceforfactory(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPlugInRemoveInstanceForFactory(_:)

*Function*

Unregisters an instance of a type with `CFPlugIn`.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPlugInRemoveInstanceForFactory(_ factoryID: CFUUID!)
```

## Parameters

- `factoryID`: The `CFUUID` object representing the plug-in factory.

## Discussion

If the instance counts of every factory in a plug-in are zero, the plug-in can be unloaded.

## See Also

### CFPlugIn Miscellaneous Functions

- [`CFPlugInAddInstanceForFactory(_:)`](cfpluginaddinstanceforfactory(__)~95e2c2.md) — Registers a new instance of a type with `CFPlugIn`.
- [`CFPlugInFindFactoriesForPlugInType(_:)`](cfpluginfindfactoriesforplugintype(__)~dd27c9.md) — Searches all registered plug-ins for factory functions capable of creating an instance of the given type.
- [`CFPlugInFindFactoriesForPlugInTypeInPlugIn(_:_:)`](cfpluginfindfactoriesforplugintypeinplugin(____)~2bf68f.md) — Searches the given plug-in for factory functions capable of creating an instance of the given type.
- [`CFPlugInGetBundle(_:)`](cfplugingetbundle(__)~35ecda.md) — Returns a plug-in’s bundle.
- [`CFPlugInGetTypeID()`](cfplugingettypeid().md) — Returns the type identifier for the `CFPlugIn` opaque type.
- [`CFPlugInIsLoadOnDemand(_:)`](cfpluginisloadondemand(__)~0a4f94.md) — Determines whether or not a plug-in is loaded on demand.
- [`CFPlugInSetLoadOnDemand(_:_:)`](cfpluginsetloadondemand(____)~3b1fcd.md) — Enables or disables load on demand for plug-ins that do dynamic registration (only when a client requests an instance of a supported type).
