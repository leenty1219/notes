---
title: "AVAssetReaderOutput"
path: /documentation/avfoundation/avassetreaderoutput
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutput
kind: class
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# AVAssetReaderOutput

*Class*

An abstract class that defines the interface to read media samples from an asset reader.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAssetReaderOutput
```

## Mentioned in

- [Tagging media with video color information](tagging-media-with-video-color-information.md)

## Overview

You add concrete output instances, such as [`AVAssetReaderTrackOutput`](avassetreadertrackoutput.md) or [`AVAssetReaderVideoCompositionOutput`](avassetreadervideocompositionoutput.md), to an asset reader to perform specific tasks.

> **Important**
>
>  If you don’t require modifying sample data in-place, set the value of the [`alwaysCopiesSampleData`](avassetreaderoutput/alwayscopiessampledata.md) property to [`false`](../swift/false.md) to prevent the output from making unnecessary copies.

## Topics

### Configuring reading

- [`alwaysCopiesSampleData`](avassetreaderoutput/alwayscopiessampledata.md) — A Boolean value that indicates whether the output vends copied sample data. *(deprecated)*
- [`supportsRandomAccess`](avassetreaderoutput/supportsrandomaccess.md) — A Boolean value that indicates whether the output supports reconfiguring the time ranges it reads. *(deprecated)*
- [`reset(forReadingTimeRanges:)`](avassetreaderoutput/reset(forreadingtimeranges_)~830575.md) — Restarts reading with a new set of time ranges. *(deprecated)*
- [`markConfigurationAsFinal()`](avassetreaderoutput/markconfigurationasfinal().md) — Tells the output that it’s finished reconfiguring time ranges, and allows the asset reader to advance to a completed state. *(deprecated)*

### Copying sample buffers

- [`copyNextSampleBuffer()`](avassetreaderoutput/copynextsamplebuffer().md) — Copies the next sample buffer from the output. *(deprecated)*
- [`AVAssetReaderOutput.Provider`](avassetreaderoutput/provider.md) — An object that reads a collection of samples of a common media type from an asset reader.
- [`AVAssetReaderOutput.RandomAccessController`](avassetreaderoutput/randomaccesscontroller.md) — Object used to reset an output provider to read specified time ranges.
- [`AVAssetReaderOutput.SupportedPayload`](avassetreaderoutput/supportedpayload.md)

### Inspecting the media type

- [`mediaType`](avassetreaderoutput/mediatype.md) — The media type of samples that the output reads.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVAssetReaderAudioMixOutput`](avassetreaderaudiomixoutput.md) — An object that reads audio samples that result from mixing audio from one or more tracks.
- [`AVAssetReaderSampleReferenceOutput`](avassetreadersamplereferenceoutput.md) — An object that reads sample references from an asset track.
- [`AVAssetReaderTrackOutput`](avassetreadertrackoutput.md) — An object that reads media data from a single track of an asset.
- [`AVAssetReaderVideoCompositionOutput`](avassetreadervideocompositionoutput.md) — An object that reads composited video frames from one or more tracks of an asset.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Media reading

- [Reading multiview 3D video files](reading-multiview-3d-video-files.md) — Render single images for the left eye and right eye from a multiview High Efficiency Video Coding format file by reading individual video frames.
- [`AVAssetReader`](avassetreader.md) — An object that reads media data from an asset.
- [`AVAssetReaderTrackOutput`](avassetreadertrackoutput.md) — An object that reads media data from a single track of an asset.
- [`AVAssetReaderAudioMixOutput`](avassetreaderaudiomixoutput.md) — An object that reads audio samples that result from mixing audio from one or more tracks.
- [`AVAssetReaderVideoCompositionOutput`](avassetreadervideocompositionoutput.md) — An object that reads composited video frames from one or more tracks of an asset.
- [`AVAssetReaderSampleReferenceOutput`](avassetreadersamplereferenceoutput.md) — An object that reads sample references from an asset track.
- [`AVAssetReaderOutputMetadataAdaptor`](avassetreaderoutputmetadataadaptor.md) — An object that creates timed metadata group objects for an asset track. *(deprecated)*
