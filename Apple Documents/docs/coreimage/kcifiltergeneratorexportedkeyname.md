---
title: "kCIFilterGeneratorExportedKeyName"
path: /documentation/coreimage/kcifiltergeneratorexportedkeyname
url: https://developer.apple.com/documentation/coreimage/kcifiltergeneratorexportedkeyname
kind: var
module: Core Image
platforms: "macOS 10.5+"
---

# kCIFilterGeneratorExportedKeyName

*Global Variable*

The key (`CIFilterGeneratorExportedKeyName`) for the name used to export the [`CIFilterGenerator`](cifiltergenerator.md) object. The associated value is a string that specifies a unique name for the filter generator object.

**Availability:** macOS 10.5+

```swift
let kCIFilterGeneratorExportedKeyName: String
```

## See Also

### Constants

- [`kCIFilterGeneratorExportedKey`](kcifiltergeneratorexportedkey.md) — The key (`CIFilterGeneratorExportedKey`) for the exported parameter. The associated value is the key name of the parameter you are exporting, such as `inputRadius`.
- [`kCIFilterGeneratorExportedKeyTargetObject`](kcifiltergeneratorexportedkeytargetobject.md) — The target object  (`CIFilterGeneratorExportedKeyTargetObject`) for the exported key. The associated value is the name of the object, such as `CIMotionBlur`.
