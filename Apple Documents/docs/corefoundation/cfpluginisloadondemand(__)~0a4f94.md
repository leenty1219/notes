---
title: "CFPlugInIsLoadOnDemand(_:)"
path: /documentation/corefoundation/cfpluginisloadondemand(_:)
url: https://developer.apple.com/documentation/corefoundation/cfpluginisloadondemand(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPlugInIsLoadOnDemand(_:)

*Function*

Determines whether or not a plug-in is loaded on demand.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPlugInIsLoadOnDemand(_ plugIn: CFPlugIn!) -> Bool
```

## Parameters

- `plugIn`: The plug-in to query.

## Return Value

`true` if the plug-in is loaded only when a client requests an instance of a supported type, otherwise  `false`.

## Discussion

Plug-ins that do static registration are load on demand by default. Plug-ins that do dynamic registration are not load on demand by default.

## See Also

### CFPlugIn Miscellaneous Functions

- [`CFPlugInAddInstanceForFactory(_:)`](cfpluginaddinstanceforfactory(__)~95e2c2.md) — Registers a new instance of a type with `CFPlugIn`.
- [`CFPlugInFindFactoriesForPlugInType(_:)`](cfpluginfindfactoriesforplugintype(__)~dd27c9.md) — Searches all registered plug-ins for factory functions capable of creating an instance of the given type.
- [`CFPlugInFindFactoriesForPlugInTypeInPlugIn(_:_:)`](cfpluginfindfactoriesforplugintypeinplugin(____)~2bf68f.md) — Searches the given plug-in for factory functions capable of creating an instance of the given type.
- [`CFPlugInGetBundle(_:)`](cfplugingetbundle(__)~35ecda.md) — Returns a plug-in’s bundle.
- [`CFPlugInGetTypeID()`](cfplugingettypeid().md) — Returns the type identifier for the `CFPlugIn` opaque type.
- [`CFPlugInRemoveInstanceForFactory(_:)`](cfpluginremoveinstanceforfactory(__)~57862f.md) — Unregisters an instance of a type with `CFPlugIn`.
- [`CFPlugInSetLoadOnDemand(_:_:)`](cfpluginsetloadondemand(____)~3b1fcd.md) — Enables or disables load on demand for plug-ins that do dynamic registration (only when a client requests an instance of a supported type).
