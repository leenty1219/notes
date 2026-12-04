---
title: "removeExportedKey(_:)"
path: /documentation/coreimage/cifiltergenerator/removeexportedkey(_:)
url: https://developer.apple.com/documentation/coreimage/cifiltergenerator/removeexportedkey(_:)
kind: method
module: Core Image
platforms: "macOS 10.5+"
---

# removeExportedKey(_:)

*Instance Method*

Removes a key that was previously exported.

**Availability:** macOS 10.5+

```swift
func removeExportedKey(_ exportedKeyName: String)
```

## Parameters

- `exportedKeyName`: The name of the key you want to remove.

## See Also

### Managing Exported Keys

- [`exportedKeys`](exportedkeys.md) — Returns an array of the exported keys.
- [`exportKey(_:from:withName:)`](exportkey(__from_withname_)~813872.md) — Exports an input or output key of an object in the filter chain.
- [`setAttributes(_:forExportedKey:)`](setattributes(__forexportedkey_)~381c59.md) — Sets a dictionary of attributes for an exported key.
