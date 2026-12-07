---
title: "unsupportedForPresetOnPlatform"
path: /documentation/avfoundation/avassetexportsession/resumptionfailurereason/unsupportedforpresetonplatform
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/resumptionfailurereason/unsupportedforpresetonplatform
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# unsupportedForPresetOnPlatform

*Type Property*

Indicates that resumption isn’t supported for this preset and platform combination.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
static let unsupportedForPresetOnPlatform: AVAssetExportSession.ResumptionFailureReason
```

## Discussion

You can continue the export, but it runs as a non-resumable (default) export.

## See Also

### Failure reasons

- [`incompatibleSessionSettings`](incompatiblesessionsettings.md) — Indicates the export session settings are incompatible with resumable export.
- [`incompatibleTemporaryDirectoryContents`](incompatibletemporarydirectorycontents.md) — Indicates that the contents of the specified temporary files directory are inconsistent with the current resuming export.
- [`temporaryDirectoryDoesNotExist`](temporarydirectorydoesnotexist.md) — Indicates that the specified temporary files directory doesn’t exist.
