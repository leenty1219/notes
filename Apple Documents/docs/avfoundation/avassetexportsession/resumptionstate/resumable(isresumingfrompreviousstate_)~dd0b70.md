---
title: "AVAssetExportSession.ResumptionState.resumable(isResumingFromPreviousState:)"
path: /documentation/avfoundation/avassetexportsession/resumptionstate/resumable(isresumingfrompreviousstate:)
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/resumptionstate/resumable(isresumingfrompreviousstate:)
kind: case
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AVAssetExportSession.ResumptionState.resumable(isResumingFromPreviousState:)

*Case*

The export session is successfully configured for resumption.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
case resumable(isResumingFromPreviousState: Bool)
```

## Parameters

- `isResumingFromPreviousState`: `true` if the export will continue from a previously interrupted state; `false` if starting/restarting from beginning.

## See Also

### Resumption states

- [`AVAssetExportSession.ResumptionState.notResumable(failureReason:)`](notresumable(failurereason_)~8f58f2.md) — The export session could not be configured for resumption.
