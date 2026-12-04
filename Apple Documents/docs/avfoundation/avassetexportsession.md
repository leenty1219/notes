---
title: "AVAssetExportSession"
path: /documentation/avfoundation/avassetexportsession
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# AVAssetExportSession

*Class*

An object that exports assets in a format that you specify using an export preset.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAssetExportSession
```

## Mentioned in

- [Exporting video to alternative formats](exporting-video-to-alternative-formats.md)

## Overview

You configure this object to export an instance of [`AVAsset`](avasset.md) by setting an export preset, an output file type, and an output URL.

## Topics

### Creating an export session

- [`init(asset:presetName:)`](avassetexportsession/init(asset_presetname_)~dfdfa2.md) — Creates an export session with a preset configuration.
- [Export presets](export-presets.md) — Configure an export session to output media in standard sizes and formats.

### Accessing export presets

- [`presetName`](avassetexportsession/presetname.md) — The name of the preset that the asset export session uses.
- [`determineCompatibleFileTypes(completionHandler:)`](avassetexportsession/determinecompatiblefiletypes(completionhandler_)~49c1d2.md) — Determines the output file types an asset export session supports writing in its current configuration.
- [`allExportPresets()`](avassetexportsession/allexportpresets().md) — Returns all available export preset names.
- [`determineCompatibility(ofExportPreset:with:outputFileType:completionHandler:)`](avassetexportsession/determinecompatibility(ofexportpreset_with_outputfiletype_completionhandler_)~e8394e.md) — Determines an export preset’s compatibility to export the asset in a container of the output file type.

### Configuring output

- [`supportedFileTypes`](avassetexportsession/supportedfiletypes.md) — An array containing the types of files the session can write.
- [`allowsParallelizedExport`](avassetexportsession/allowsparallelizedexport.md) — A Boolean value that indicates whether the session can parallelize its export operation.
- [`shouldOptimizeForNetworkUse`](avassetexportsession/shouldoptimizefornetworkuse.md) — A Boolean value that indicates whether to optimize the movie for network use.
- [`canPerformMultiplePassesOverSourceMediaData`](avassetexportsession/canperformmultiplepassesoversourcemediadata.md) — A Boolean value that indicates whether the export session can perform multiple passes over the source media to achieve better results.
- [`timeRange`](avassetexportsession/timerange.md) — The time range of the source asset to export.
- [`fileLengthLimit`](avassetexportsession/filelengthlimit.md) — The file length that the output of the session must not exceed.
- [`directoryForTemporaryFiles`](avassetexportsession/directoryfortemporaryfiles.md) — A directory suitable to store temporary files that the export process generates.

### Configuring metadata

- [`metadata`](avassetexportsession/metadata.md) — The metadata an export session writes to the output container file.
- [`metadataItemFilter`](avassetexportsession/metadataitemfilter.md) — An object the export session uses to filter the metadata items it transfers to the output asset.

### Configuring video output

- [`videoComposition`](avassetexportsession/videocomposition.md) — An optional object that provides instructions for how to composite frames of video.
- [`customVideoCompositor`](avassetexportsession/customvideocompositor.md) — An optional custom object to use when compositing video frames.

### Configuring track groups

- [`audioTrackGroupHandling`](avassetexportsession/audiotrackgrouphandling.md) — A policy that defines how the session exports alternate audio tracks.
- [`AVAssetTrackGroupOutputHandling`](avassettrackgroupoutputhandling.md) — A type that specifies policies for how an export session processes alternate tracks in a track group.

### Configuring audio output

- [`audioMix`](avassetexportsession/audiomix.md) — The parameters for audio mixing and an indication of whether to enable nondefault audio mixing for export.
- [`audioTimePitchAlgorithm`](avassetexportsession/audiotimepitchalgorithm.md) — A processing algorithm for managing audio pitch for scaled audio edits.

### Exporting media

- [`export(to:as:isolation:)`](avassetexportsession/export(to_as_isolation_)~3bb692.md) — Exports the asset to the output location in the specified file type.

### Monitoring export progress

- [`states(updateInterval:)`](avassetexportsession/states(updateinterval_)~a5fdee.md) — Monitors the progress state of an export operation.
- [`AVAssetExportSession.State`](avassetexportsession/state.md) — Constants that indicate the state of an export operation.
- [`AVAssetExportSession.Status`](avassetexportsession/status-swift.enum.md) — Values that indicate the state of an export session.

### Estimating file length and duration

- [`estimateOutputFileLength(completionHandler:)`](avassetexportsession/estimateoutputfilelength(completionhandler_)~ee8af3.md) — Starts estimating the output file length of the export while considering the asset, preset, and time range configuration of the export session.

### Estimating duration

- [`estimateMaximumDuration(completionHandler:)`](avassetexportsession/estimatemaximumduration(completionhandler_)~24a66a.md) — Starts estimating the maximum duration of the export while considering the asset, preset, and time range configuration of the export session.

### Accessing the asset

- [`asset`](avassetexportsession/asset.md) — An asset that a session exports.

### Configuring resumable export

- [`configureForResumableExport()`](avassetexportsession/configureforresumableexport().md) — Configures the export session for resumable export.
- [`AVAssetExportSession.ResumptionState`](avassetexportsession/resumptionstate.md) — Represents the resumption state of the export session.
- [`AVAssetExportSession.ResumptionFailureReason`](avassetexportsession/resumptionfailurereason.md) — The reason that configuring the export session for resumption failed.

### Deprecated

- [Deprecated symbols](avassetexportsession-deprecated-symbols.md) — Review unsupported symbols and their replacements.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Media export

- [Exporting video to alternative formats](exporting-video-to-alternative-formats.md) — Convert an existing movie file to a different format.
