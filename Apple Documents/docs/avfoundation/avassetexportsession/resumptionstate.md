---
title: "AVAssetExportSession.ResumptionState"
path: /documentation/avfoundation/avassetexportsession/resumptionstate
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/resumptionstate
kind: enum
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AVAssetExportSession.ResumptionState

*Enumeration*

Represents the resumption state of the export session.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
enum ResumptionState
```

## Overview

After calling `configureForResumableExport()`, this returned state details whether the export is successfully configured as resumable or not, and provides additional relevant information.

## Topics

### Resumption states

- [`AVAssetExportSession.ResumptionState.resumable(isResumingFromPreviousState:)`](resumptionstate/resumable(isresumingfrompreviousstate_)~dd0b70.md) — The export session is successfully configured for resumption.
- [`AVAssetExportSession.ResumptionState.notResumable(failureReason:)`](resumptionstate/notresumable(failurereason_)~8f58f2.md) — The export session could not be configured for resumption.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring resumable export

- [`configureForResumableExport()`](configureforresumableexport().md) — Configures the export session for resumable export.
- [`AVAssetExportSession.ResumptionFailureReason`](resumptionfailurereason.md) — The reason that configuring the export session for resumption failed.
