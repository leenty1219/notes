---
title: "presetName"
path: /documentation/avfoundation/avassetexportsession/presetname
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/presetname
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# presetName

*Instance Property*

The name of the preset that the asset export session uses.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var presetName: String { get }
```

## Discussion

See [Export presets](../export-presets.md) for values an asset export session supports.

This property is key-value observable.

## See Also

### Accessing export presets

- [`determineCompatibleFileTypes(completionHandler:)`](determinecompatiblefiletypes(completionhandler_)~49c1d2.md) — Determines the output file types an asset export session supports writing in its current configuration.
- [`allExportPresets()`](allexportpresets().md) — Returns all available export preset names.
- [`determineCompatibility(ofExportPreset:with:outputFileType:completionHandler:)`](determinecompatibility(ofexportpreset_with_outputfiletype_completionhandler_)~e8394e.md) — Determines an export preset’s compatibility to export the asset in a container of the output file type.
