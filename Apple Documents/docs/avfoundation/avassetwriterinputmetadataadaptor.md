---
title: "AVAssetWriterInputMetadataAdaptor"
path: /documentation/avfoundation/avassetwriterinputmetadataadaptor
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinputmetadataadaptor
kind: class
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# AVAssetWriterInputMetadataAdaptor

*Class*

An object that appends timed metadata groups to an asset writer input.

**Availability:** iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
class AVAssetWriterInputMetadataAdaptor
```

## Overview

Use a metadata adaptor to append track-level metadata, packaged as instances of [`AVTimedMetadataGroup`](avtimedmetadatagroup.md), to an asset writer input.

## Topics

### Creating an input metadata adaptor

- [`init(assetWriterInput:)`](avassetwriterinputmetadataadaptor/init(assetwriterinput_)~7428fa.md) — Creates a metadata group adaptor to append timed metadata groups to write to an output file. *(deprecated)*

### Appending timed metadata

- [`append(_:)`](avassetwriterinputmetadataadaptor/append(__)~1fd0af.md) — Appends a timed metadata group to the adaptor. *(deprecated)*

### Accessing the input

- [`assetWriterInput`](avassetwriterinputmetadataadaptor/assetwriterinput.md) — The input for the metadata adaptor. *(deprecated)*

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

### Media writing

- [Converting projected video to Apple Projected Media Profile](converting-projected-video-to-apple-projected-media-profile.md) — Convert content with equirectangular or half-equirectangular projection to APMP.
- [Converting side-by-side 3D video to multiview HEVC and spatial video](converting-side-by-side-3d-video-to-multiview-hevc-and-spatial-video.md) — Create video content for visionOS by converting an existing 3D HEVC file to a multiview HEVC format, optionally adding spatial metadata to create a spatial video.
- [Adding a display mask rectangle metadata track to a movie file](adding-a-display-mask-rectangle-metadata-track-to-a-movie-file.md) — Show a specific area of a video by using timed display mask rectangle metadata.
- [Writing fragmented MPEG-4 files for HTTP Live Streaming](writing-fragmented-mpeg-4-files-for-http-live-streaming.md) — Create an HTTP Live Streaming presentation by turning a movie file into a sequence of fragmented MPEG-4 files.
- [Creating spatial photos and videos with spatial metadata](../imageio/creating-spatial-photos-and-videos-with-spatial-metadata.md) — Add spatial metadata to stereo photos and videos to create spatial media for viewing on Apple Vision Pro.
- [Tagging media with video color information](tagging-media-with-video-color-information.md) — Inspect and set video color space information when writing and transcoding media.
- [Evaluating an app’s video color](evaluating-an-app-s-video-color.md) — Check color reproduction for a video in your app by using test patterns, video test equipment, and light-measurement instruments.
- [`AVOutputSettingsAssistant`](avoutputsettingsassistant.md) — An object that builds audio and video output settings dictionaries.
- [`AVAssetWriter`](avassetwriter.md) — An object that writes media data to a container file.
- [`AVAssetWriterInput`](avassetwriterinput.md) — An object that appends media samples to a track in an asset writer’s output file.
- [`AVAssetWriterInputPixelBufferAdaptor`](avassetwriterinputpixelbufferadaptor.md) — An object that appends video samples to an asset writer input. *(deprecated)*
- [`AVAssetWriterInputTaggedPixelBufferGroupAdaptor`](avassetwriterinputtaggedpixelbuffergroupadaptor.md) — An object that appends tagged buffer groups to an asset writer input. *(deprecated)*
- [`AVAssetWriterInputGroup`](avassetwriterinputgroup.md) — A group of inputs with tracks that are mutually exclusive to each other for playback or processing.
