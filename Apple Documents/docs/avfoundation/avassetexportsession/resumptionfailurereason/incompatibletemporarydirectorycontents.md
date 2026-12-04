---
title: "incompatibleTemporaryDirectoryContents"
path: /documentation/avfoundation/avassetexportsession/resumptionfailurereason/incompatibletemporarydirectorycontents
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/resumptionfailurereason/incompatibletemporarydirectorycontents
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# incompatibleTemporaryDirectoryContents

*Type Property*

Indicates that the contents of the specified temporary files directory are inconsistent with the current resuming export.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
static let incompatibleTemporaryDirectoryContents: AVAssetExportSession.ResumptionFailureReason
```

## Discussion

You’re likely aliasing two distinct exports together. Use a unique temporary files directory for each export, or clear the directory before resuming.

## See Also

### Failure reasons

- [`incompatibleSessionSettings`](incompatiblesessionsettings.md) — Indicates the export session settings are incompatible with resumable export.
- [`temporaryDirectoryDoesNotExist`](temporarydirectorydoesnotexist.md) — Indicates that the specified temporary files directory doesn’t exist.
- [`unsupportedForPresetOnPlatform`](unsupportedforpresetonplatform.md) — Indicates that resumption isn’t supported for this preset and platform combination.
