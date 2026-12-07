---
title: "incompatibleSessionSettings"
path: /documentation/avfoundation/avassetexportsession/resumptionfailurereason/incompatiblesessionsettings
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/resumptionfailurereason/incompatiblesessionsettings
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# incompatibleSessionSettings

*Type Property*

Indicates the export session settings are incompatible with resumable export.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
static let incompatibleSessionSettings: AVAssetExportSession.ResumptionFailureReason
```

## See Also

### Failure reasons

- [`incompatibleTemporaryDirectoryContents`](incompatibletemporarydirectorycontents.md) — Indicates that the contents of the specified temporary files directory are inconsistent with the current resuming export.
- [`temporaryDirectoryDoesNotExist`](temporarydirectorydoesnotexist.md) — Indicates that the specified temporary files directory doesn’t exist.
- [`unsupportedForPresetOnPlatform`](unsupportedforpresetonplatform.md) — Indicates that resumption isn’t supported for this preset and platform combination.
