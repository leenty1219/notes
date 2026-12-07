---
title: "exportedKeys"
path: /documentation/coreimage/cifiltergenerator/exportedkeys
url: https://developer.apple.com/documentation/coreimage/cifiltergenerator/exportedkeys
kind: property
module: Core Image
platforms: "macOS 10.5+"
---

# exportedKeys

*Instance Property*

Returns an array of the exported keys.

**Availability:** macOS 10.5+

```swift
var exportedKeys: [AnyHashable : Any] { get }
```

## Return Value

An array of dictionaries that describe the exported key and target object. See [`kCIFilterGeneratorExportedKey`](../kcifiltergeneratorexportedkey.md), [`kCIFilterGeneratorExportedKeyTargetObject`](../kcifiltergeneratorexportedkeytargetobject.md),  and [`kCIFilterGeneratorExportedKey`](../kcifiltergeneratorexportedkey.md) for keys used in the dictionary.

## Discussion

This method returns the keys that you exported using the [`exportKey(_:from:withName:)`](exportkey(__from_withname_)~813872.md) method or that were exported before being written to the file from which you read the filter chain.

## See Also

### Managing Exported Keys

- [`exportKey(_:from:withName:)`](exportkey(__from_withname_)~813872.md) — Exports an input or output key of an object in the filter chain.
- [`removeExportedKey(_:)`](removeexportedkey(__)~45ade7.md) — Removes a key that was previously exported.
- [`setAttributes(_:forExportedKey:)`](setattributes(__forexportedkey_)~381c59.md) — Sets a dictionary of attributes for an exported key.
