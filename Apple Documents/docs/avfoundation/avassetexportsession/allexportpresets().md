---
title: "allExportPresets()"
path: /documentation/avfoundation/avassetexportsession/allexportpresets()
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/allexportpresets()
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# allExportPresets()

*Type Method*

Returns all available export preset names.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
class func allExportPresets() -> [String]
```

## Return Value

See [Export presets](../export-presets.md) for values an asset export session supports.

## Discussion

Not all presets are compatible with all assets.

## See Also

### Accessing export presets

- [`presetName`](presetname.md) — The name of the preset that the asset export session uses.
- [`determineCompatibleFileTypes(completionHandler:)`](determinecompatiblefiletypes(completionhandler_)~49c1d2.md) — Determines the output file types an asset export session supports writing in its current configuration.
- [`determineCompatibility(ofExportPreset:with:outputFileType:completionHandler:)`](determinecompatibility(ofexportpreset_with_outputfiletype_completionhandler_)~e8394e.md) — Determines an export preset’s compatibility to export the asset in a container of the output file type.
