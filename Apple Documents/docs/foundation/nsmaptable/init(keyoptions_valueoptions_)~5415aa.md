---
title: "init(keyOptions:valueOptions:)"
path: /documentation/foundation/nsmaptable/init(keyoptions:valueoptions:)
url: https://developer.apple.com/documentation/foundation/nsmaptable/init(keyoptions:valueoptions:)
kind: init
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(keyOptions:valueOptions:)

*Initializer*

Returns a new map table, initialized with the given options

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(keyOptions: NSPointerFunctions.Options = [], valueOptions: NSPointerFunctions.Options = [])
```

## Parameters

- `keyOptions`: A bit field that specifies the options for the keys in the map table. For possible values, see [`NSMapTableOptions`](../nsmaptableoptions.md).
- `valueOptions`: A bit field that specifies the options for the values in the map table. For possible values, see [`NSMapTableOptions`](../nsmaptableoptions.md).

## Return Value

A new map table, initialized with the given options.

## See Also

### Creating and Initializing a Map Table

- [`init(keyOptions:valueOptions:capacity:)`](init(keyoptions_valueoptions_capacity_)~e9d3fb.md) — Returns a map table, initialized with the given options.
- [`init(keyPointerFunctions:valuePointerFunctions:capacity:)`](init(keypointerfunctions_valuepointerfunctions_capacity_)~812d87.md) — Returns a map table, initialized with the given functions.
- [`strongToStrongObjects()`](strongtostrongobjects().md) — Returns a new map table object which has strong references to the keys and values.
- [`weakToStrongObjects()`](weaktostrongobjects().md) — Returns a new map table object which has weak references to the keys and strong references to the values.
- [`strongToWeakObjects()`](strongtoweakobjects().md) — Returns a new map table object which has strong references to the keys and weak references to the values.
- [`weakToWeakObjects()`](weaktoweakobjects().md) — Returns a new map table object which has weak references to the keys and values.
- [`NSMapTableOptions`](../nsmaptableoptions.md) — Constants used as components in a bitfield to specify the behavior of elements (keys and values) in an `NSMapTable` object.
