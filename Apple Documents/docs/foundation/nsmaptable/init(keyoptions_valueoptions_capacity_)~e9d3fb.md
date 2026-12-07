---
title: "init(keyOptions:valueOptions:capacity:)"
path: /documentation/foundation/nsmaptable/init(keyoptions:valueoptions:capacity:)
url: https://developer.apple.com/documentation/foundation/nsmaptable/init(keyoptions:valueoptions:capacity:)
kind: init
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(keyOptions:valueOptions:capacity:)

*Initializer*

Returns a map table, initialized with the given options.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(keyOptions: NSPointerFunctions.Options = [], valueOptions: NSPointerFunctions.Options = [], capacity initialCapacity: Int)
```

## Parameters

- `keyOptions`: A bit field that specifies the options for the keys in the map table. For possible values, see [`NSMapTableOptions`](../nsmaptableoptions.md).
- `valueOptions`: A bit field that specifies the options for the values in the map table. For possible values, see [`NSMapTableOptions`](../nsmaptableoptions.md).
- `initialCapacity`: The initial capacity of the map table. This is just a hint; the map table may subsequently grow and shrink as required.

## Return Value

A map table initialized using the given options.

## Discussion

`values` must contain entries at all the indexes specified in `keys`.

## See Also

### Related Documentation

- [Collections Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Collections/Collections.html#//apple_ref/doc/uid/10000034i)

### Creating and Initializing a Map Table

- [`init(keyOptions:valueOptions:)`](init(keyoptions_valueoptions_)~5415aa.md) — Returns a new map table, initialized with the given options
- [`init(keyPointerFunctions:valuePointerFunctions:capacity:)`](init(keypointerfunctions_valuepointerfunctions_capacity_)~812d87.md) — Returns a map table, initialized with the given functions.
- [`strongToStrongObjects()`](strongtostrongobjects().md) — Returns a new map table object which has strong references to the keys and values.
- [`weakToStrongObjects()`](weaktostrongobjects().md) — Returns a new map table object which has weak references to the keys and strong references to the values.
- [`strongToWeakObjects()`](strongtoweakobjects().md) — Returns a new map table object which has strong references to the keys and weak references to the values.
- [`weakToWeakObjects()`](weaktoweakobjects().md) — Returns a new map table object which has weak references to the keys and values.
- [`NSMapTableOptions`](../nsmaptableoptions.md) — Constants used as components in a bitfield to specify the behavior of elements (keys and values) in an `NSMapTable` object.
