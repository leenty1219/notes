---
title: "init(keyPointerFunctions:valuePointerFunctions:capacity:)"
path: /documentation/foundation/nsmaptable/init(keypointerfunctions:valuepointerfunctions:capacity:)
url: https://developer.apple.com/documentation/foundation/nsmaptable/init(keypointerfunctions:valuepointerfunctions:capacity:)
kind: init
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(keyPointerFunctions:valuePointerFunctions:capacity:)

*Initializer*

Returns a map table, initialized with the given functions.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(keyPointerFunctions keyFunctions: NSPointerFunctions, valuePointerFunctions valueFunctions: NSPointerFunctions, capacity initialCapacity: Int)
```

## Parameters

- `keyFunctions`: The functions the map table uses to manage keys.
- `valueFunctions`: The functions the map table uses to manage values.
- `initialCapacity`: The initial capacity of the map table. This is just a hint; the map table may subsequently grow and shrink as required.

## Return Value

A map table, initialized with the given functions.

## See Also

### Creating and Initializing a Map Table

- [`init(keyOptions:valueOptions:capacity:)`](init(keyoptions_valueoptions_capacity_)~e9d3fb.md) — Returns a map table, initialized with the given options.
- [`init(keyOptions:valueOptions:)`](init(keyoptions_valueoptions_)~5415aa.md) — Returns a new map table, initialized with the given options
- [`strongToStrongObjects()`](strongtostrongobjects().md) — Returns a new map table object which has strong references to the keys and values.
- [`weakToStrongObjects()`](weaktostrongobjects().md) — Returns a new map table object which has weak references to the keys and strong references to the values.
- [`strongToWeakObjects()`](strongtoweakobjects().md) — Returns a new map table object which has strong references to the keys and weak references to the values.
- [`weakToWeakObjects()`](weaktoweakobjects().md) — Returns a new map table object which has weak references to the keys and values.
- [`NSMapTableOptions`](../nsmaptableoptions.md) — Constants used as components in a bitfield to specify the behavior of elements (keys and values) in an `NSMapTable` object.
