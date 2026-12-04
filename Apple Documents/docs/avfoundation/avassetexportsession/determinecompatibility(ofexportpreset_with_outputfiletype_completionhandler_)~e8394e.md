---
title: "determineCompatibility(ofExportPreset:with:outputFileType:completionHandler:)"
path: /documentation/avfoundation/avassetexportsession/determinecompatibility(ofexportpreset:with:outputfiletype:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/determinecompatibility(ofexportpreset:with:outputfiletype:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# determineCompatibility(ofExportPreset:with:outputFileType:completionHandler:)

*Type Method*

Determines an export preset’s compatibility to export the asset in a container of the output file type.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
class func determineCompatibility(ofExportPreset presetName: String, with asset: AVAsset, outputFileType: AVFileType?, completionHandler handler: @escaping @Sendable (Bool) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
class func compatibility(ofExportPreset presetName: String, with asset: AVAsset, outputFileType: AVFileType?) async -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `presetName`: The name of the preset whose compatibility you want to test. See [Export presets](../export-presets.md) for preset values an asset export session supports.
- `asset`: The asset to export.
- `outputFileType`: The file type of the output container.
- `handler`: A callback the system passes a Boolean result when it determines the compatibility of the preset.

## See Also

### Accessing export presets

- [`presetName`](presetname.md) — The name of the preset that the asset export session uses.
- [`determineCompatibleFileTypes(completionHandler:)`](determinecompatiblefiletypes(completionhandler_)~49c1d2.md) — Determines the output file types an asset export session supports writing in its current configuration.
- [`allExportPresets()`](allexportpresets().md) — Returns all available export preset names.
