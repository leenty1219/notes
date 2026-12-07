---
title: "determineCompatibleFileTypes(completionHandler:)"
path: /documentation/avfoundation/avassetexportsession/determinecompatiblefiletypes(completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/determinecompatiblefiletypes(completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# determineCompatibleFileTypes(completionHandler:)

*Instance Method*

Determines the output file types an asset export session supports writing in its current configuration.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
func determineCompatibleFileTypes(completionHandler handler: @escaping @Sendable ([AVFileType]) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
var compatibleFileTypes: [AVFileType] { get async }
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `handler`: A callback the system passes an array of [`AVFileType`](../avfiletype.md) structures when it determines the compatible file types.

## See Also

### Accessing export presets

- [`presetName`](presetname.md) — The name of the preset that the asset export session uses.
- [`allExportPresets()`](allexportpresets().md) — Returns all available export preset names.
- [`determineCompatibility(ofExportPreset:with:outputFileType:completionHandler:)`](determinecompatibility(ofexportpreset_with_outputfiletype_completionhandler_)~e8394e.md) — Determines an export preset’s compatibility to export the asset in a container of the output file type.
