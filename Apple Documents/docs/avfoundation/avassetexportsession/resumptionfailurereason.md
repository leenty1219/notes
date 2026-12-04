---
title: "AVAssetExportSession.ResumptionFailureReason"
path: /documentation/avfoundation/avassetexportsession/resumptionfailurereason
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/resumptionfailurereason
kind: struct
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AVAssetExportSession.ResumptionFailureReason

*Structure*

The reason that configuring the export session for resumption failed.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
struct ResumptionFailureReason
```

## Topics

### Creating a failure reason

- [`init(_:)`](resumptionfailurereason/init(__)~00a2b9.md)
- [`init(rawValue:)`](resumptionfailurereason/init(rawvalue_)~856649.md)

### Failure reasons

- [`incompatibleSessionSettings`](resumptionfailurereason/incompatiblesessionsettings.md) — Indicates the export session settings are incompatible with resumable export.
- [`incompatibleTemporaryDirectoryContents`](resumptionfailurereason/incompatibletemporarydirectorycontents.md) — Indicates that the contents of the specified temporary files directory are inconsistent with the current resuming export.
- [`temporaryDirectoryDoesNotExist`](resumptionfailurereason/temporarydirectorydoesnotexist.md) — Indicates that the specified temporary files directory doesn’t exist.
- [`unsupportedForPresetOnPlatform`](resumptionfailurereason/unsupportedforpresetonplatform.md) — Indicates that resumption isn’t supported for this preset and platform combination.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring resumable export

- [`configureForResumableExport()`](configureforresumableexport().md) — Configures the export session for resumable export.
- [`AVAssetExportSession.ResumptionState`](resumptionstate.md) — Represents the resumption state of the export session.
