---
title: "setAttributes(_:forExportedKey:)"
path: /documentation/coreimage/cifiltergenerator/setattributes(_:forexportedkey:)
url: https://developer.apple.com/documentation/coreimage/cifiltergenerator/setattributes(_:forexportedkey:)
kind: method
module: Core Image
platforms: "macOS 10.5+"
---

# setAttributes(_:forExportedKey:)

*Instance Method*

Sets a dictionary of attributes for an exported key.

**Availability:** macOS 10.5+

```swift
func setAttributes(_ attributes: [AnyHashable : Any], forExportedKey key: String)
```

## Parameters

- `attributes`: A dictionary that describes the attributes associated with the specified key.
- `key`: The exported key whose attributes you want to set.

## Discussion

By default, the exported key inherits the attributes from its original key and target object. You can use this method to change one or more of the existing attributes for the key, such as the default value or maximum value. For more information on attributes, see [`CIFilter`](../cifilter-swift.class.md) and [Core Image Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreImaging/ci_intro/ci_intro.html#//apple_ref/doc/uid/TP30001185).

## See Also

### Managing Exported Keys

- [`exportedKeys`](exportedkeys.md) — Returns an array of the exported keys.
- [`exportKey(_:from:withName:)`](exportkey(__from_withname_)~813872.md) — Exports an input or output key of an object in the filter chain.
- [`removeExportedKey(_:)`](removeexportedkey(__)~45ade7.md) — Removes a key that was previously exported.
