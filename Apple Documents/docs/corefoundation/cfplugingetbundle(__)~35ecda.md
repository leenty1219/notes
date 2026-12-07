---
title: "CFPlugInGetBundle(_:)"
path: /documentation/corefoundation/cfplugingetbundle(_:)
url: https://developer.apple.com/documentation/corefoundation/cfplugingetbundle(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPlugInGetBundle(_:)

*Function*

Returns a plug-in’s bundle.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPlugInGetBundle(_ plugIn: CFPlugIn!) -> CFBundle!
```

## Parameters

- `plugIn`: The plug-in whose bundle to obtain.

## Return Value

The bundle for `plugIn`. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## Discussion

You should *always* use this function to get a plug-in’s bundle. Never attempt to access the plug-in directly as a bundle.

## See Also

### CFPlugIn Miscellaneous Functions

- [`CFPlugInAddInstanceForFactory(_:)`](cfpluginaddinstanceforfactory(__)~95e2c2.md) — Registers a new instance of a type with `CFPlugIn`.
- [`CFPlugInFindFactoriesForPlugInType(_:)`](cfpluginfindfactoriesforplugintype(__)~dd27c9.md) — Searches all registered plug-ins for factory functions capable of creating an instance of the given type.
- [`CFPlugInFindFactoriesForPlugInTypeInPlugIn(_:_:)`](cfpluginfindfactoriesforplugintypeinplugin(____)~2bf68f.md) — Searches the given plug-in for factory functions capable of creating an instance of the given type.
- [`CFPlugInGetTypeID()`](cfplugingettypeid().md) — Returns the type identifier for the `CFPlugIn` opaque type.
- [`CFPlugInIsLoadOnDemand(_:)`](cfpluginisloadondemand(__)~0a4f94.md) — Determines whether or not a plug-in is loaded on demand.
- [`CFPlugInRemoveInstanceForFactory(_:)`](cfpluginremoveinstanceforfactory(__)~57862f.md) — Unregisters an instance of a type with `CFPlugIn`.
- [`CFPlugInSetLoadOnDemand(_:_:)`](cfpluginsetloadondemand(____)~3b1fcd.md) — Enables or disables load on demand for plug-ins that do dynamic registration (only when a client requests an instance of a supported type).
