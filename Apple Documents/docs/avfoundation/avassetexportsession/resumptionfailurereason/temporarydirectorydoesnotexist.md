---
title: "temporaryDirectoryDoesNotExist"
path: /documentation/avfoundation/avassetexportsession/resumptionfailurereason/temporarydirectorydoesnotexist
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/resumptionfailurereason/temporarydirectorydoesnotexist
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# temporaryDirectoryDoesNotExist

*Type Property*

Indicates that the specified temporary files directory doesn’t exist.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
static let temporaryDirectoryDoesNotExist: AVAssetExportSession.ResumptionFailureReason
```

## Discussion

Create the temporary files directory and call [`configureForResumableExportWithCompletionHandler:`](../configureforresumableexportwithcompletionhandler_~e226c6.md) again.

## See Also

### Failure reasons

- [`incompatibleSessionSettings`](incompatiblesessionsettings.md) — Indicates the export session settings are incompatible with resumable export.
- [`incompatibleTemporaryDirectoryContents`](incompatibletemporarydirectorycontents.md) — Indicates that the contents of the specified temporary files directory are inconsistent with the current resuming export.
- [`unsupportedForPresetOnPlatform`](unsupportedforpresetonplatform.md) — Indicates that resumption isn’t supported for this preset and platform combination.
