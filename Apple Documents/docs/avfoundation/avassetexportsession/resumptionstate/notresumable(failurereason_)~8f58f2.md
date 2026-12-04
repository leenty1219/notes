---
title: "AVAssetExportSession.ResumptionState.notResumable(failureReason:)"
path: /documentation/avfoundation/avassetexportsession/resumptionstate/notresumable(failurereason:)
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/resumptionstate/notresumable(failurereason:)
kind: case
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AVAssetExportSession.ResumptionState.notResumable(failureReason:)

*Case*

The export session could not be configured for resumption.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
case notResumable(failureReason: AVAssetExportSession.ResumptionFailureReason)
```

## Parameters

- `failureReason`: The reason why resumption was not successfully configured.

## See Also

### Resumption states

- [`AVAssetExportSession.ResumptionState.resumable(isResumingFromPreviousState:)`](resumable(isresumingfrompreviousstate_)~dd0b70.md) — The export session is successfully configured for resumption.
