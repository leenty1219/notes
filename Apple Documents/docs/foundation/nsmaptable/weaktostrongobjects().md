---
title: "weakToStrongObjects()"
path: /documentation/foundation/nsmaptable/weaktostrongobjects()
url: https://developer.apple.com/documentation/foundation/nsmaptable/weaktostrongobjects()
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# weakToStrongObjects()

*Type Method*

Returns a new map table object which has weak references to the keys and strong references to the values.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func weakToStrongObjects() -> NSMapTable<KeyType, ObjectType>
```

## Return Value

A new map table object which has weak references to the keys and strong references to the values.

## Discussion

Use of weak-to-strong map tables is not recommended. The strong values for weak keys which get zeroed out continue to be maintained until the map table resizes itself.

## See Also

### Creating and Initializing a Map Table

- [`init(keyOptions:valueOptions:capacity:)`](init(keyoptions_valueoptions_capacity_)~e9d3fb.md) — Returns a map table, initialized with the given options.
- [`init(keyOptions:valueOptions:)`](init(keyoptions_valueoptions_)~5415aa.md) — Returns a new map table, initialized with the given options
- [`init(keyPointerFunctions:valuePointerFunctions:capacity:)`](init(keypointerfunctions_valuepointerfunctions_capacity_)~812d87.md) — Returns a map table, initialized with the given functions.
- [`strongToStrongObjects()`](strongtostrongobjects().md) — Returns a new map table object which has strong references to the keys and values.
- [`strongToWeakObjects()`](strongtoweakobjects().md) — Returns a new map table object which has strong references to the keys and weak references to the values.
- [`weakToWeakObjects()`](weaktoweakobjects().md) — Returns a new map table object which has weak references to the keys and values.
- [`NSMapTableOptions`](../nsmaptableoptions.md) — Constants used as components in a bitfield to specify the behavior of elements (keys and values) in an `NSMapTable` object.
