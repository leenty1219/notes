---
title: "AVAssetReader"
path: /documentation/avfoundation/avassetreader
url: https://developer.apple.com/documentation/avfoundation/avassetreader
kind: class
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# AVAssetReader

*Class*

An object that reads media data from an asset.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAssetReader
```

## Overview

Use an asset reader to read media data from instances of [`AVAsset`](avasset.md). The assets you read may represent file-based media like QuickTime movies or MPEG-4 files, or media that you compose from multiple sources using [`AVComposition`](avcomposition.md).

## Topics

### Creating an asset reader

- [`init(asset:)`](avassetreader/init(asset_)~31277b.md) — Creates an object to read media data from an asset.

### Managing outputs

- [`canAdd(_:)`](avassetreader/canadd(__)~75646e.md) — Determines whether you can add the output to the asset reader.
- [`add(_:)`](avassetreader/add(__)~29d7c7.md) — Adds an output to the reader. *(deprecated)*
- [`outputs`](avassetreader/outputs.md) — The outputs from which you read media data.

### Accessing output providers

- [`outputProvider(for:)`](avassetreader/outputprovider(for_)~9c2492.md) — Attaches the output to the reader and returns an output provider for reading sample buffers.
- [`outputProviderWithRandomAccess(for:)`](avassetreader/outputproviderwithrandomaccess(for_)~aaf8fb.md) — Attaches the output to the reader and returns a tuple with an output provider for reading sample buffers, and an associated random access controller.
- [`outputCaptionProvider(for:validationDelegate:)`](avassetreader/outputcaptionprovider(for_validationdelegate_)~ad67d1.md) — Attaches the output to the reader and returns an output provider for reading caption groups.
- [`outputCaptionProviderWithRandomAccess(for:validationDelegate:)`](avassetreader/outputcaptionproviderwithrandomaccess(for_validationdelegate_)~8d136a.md) — Attaches the output to the reader and returns a tuple with an output provider for reading caption groups, and an associated random access controller.
- [`outputMetadataProvider(for:)`](avassetreader/outputmetadataprovider(for_)~b0a784.md) — Attaches the output to the reader and returns an output provider for reading timed metadata groups.
- [`outputMetadataProviderWithRandomAccess(for:)`](avassetreader/outputmetadataproviderwithrandomaccess(for_)~4b1840.md) — Attaches the output to the reader and returns a tuple with an output provider for timed metadata groups buffers, and an associated random access controller.

### Configuring reading

- [`timeRange`](avassetreader/timerange.md) — The time range within the asset to read.
- [`status`](avassetreader/status-swift.property.md) — The status of reading sample buffers from the asset.
- [`AVAssetReader.Status`](avassetreader/status-swift.enum.md) — Values that represent the possible states of an asset reader.
- [`error`](avassetreader/error.md) — An error that describes the reason for a failure.

### Controlling reading

- [`start()`](avassetreader/start().md) — Prepares the reader to read media data from the asset.
- [`startReading()`](avassetreader/startreading().md) — Prepares the asset reader to start reading sample buffers from the asset. *(deprecated)*
- [`cancelReading()`](avassetreader/cancelreading().md) — Cancels any background work and stops the reader’s outputs from reading more samples.

### Inspecting the asset

- [`asset`](avassetreader/asset.md) — The asset from which to read media data.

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

### Media reading

- [Reading multiview 3D video files](reading-multiview-3d-video-files.md) — Render single images for the left eye and right eye from a multiview High Efficiency Video Coding format file by reading individual video frames.
- [`AVAssetReaderOutput`](avassetreaderoutput.md) — An abstract class that defines the interface to read media samples from an asset reader.
- [`AVAssetReaderTrackOutput`](avassetreadertrackoutput.md) — An object that reads media data from a single track of an asset.
- [`AVAssetReaderAudioMixOutput`](avassetreaderaudiomixoutput.md) — An object that reads audio samples that result from mixing audio from one or more tracks.
- [`AVAssetReaderVideoCompositionOutput`](avassetreadervideocompositionoutput.md) — An object that reads composited video frames from one or more tracks of an asset.
- [`AVAssetReaderSampleReferenceOutput`](avassetreadersamplereferenceoutput.md) — An object that reads sample references from an asset track.
- [`AVAssetReaderOutputMetadataAdaptor`](avassetreaderoutputmetadataadaptor.md) — An object that creates timed metadata group objects for an asset track. *(deprecated)*
