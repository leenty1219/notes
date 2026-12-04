---
title: "AVAssetReaderOutputMetadataAdaptor"
path: /documentation/avfoundation/avassetreaderoutputmetadataadaptor
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutputmetadataadaptor
kind: class
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# AVAssetReaderOutputMetadataAdaptor

*Class*

An object that creates timed metadata group objects for an asset track.

**Availability:** iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
class AVAssetReaderOutputMetadataAdaptor
```

## Topics

### Creating a metadata adaptor

- [`init(assetReaderTrackOutput:)`](avassetreaderoutputmetadataadaptor/init(assetreadertrackoutput_)~61814d.md) — Creates an object that reads timed metadata groups from an asset reader output. *(deprecated)*

### Retrieving timed metadata groups

- [`nextTimedMetadataGroup()`](avassetreaderoutputmetadataadaptor/nexttimedmetadatagroup().md) — Returns the next timed metadata group for the asset reader output. *(deprecated)*

### Inspecting the track output

- [`assetReaderTrackOutput`](avassetreaderoutputmetadataadaptor/assetreadertrackoutput.md) — The asset reader track output that provides the timed metadata groups. *(deprecated)*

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
- [`AVAssetReader`](avassetreader.md) — An object that reads media data from an asset.
- [`AVAssetReaderOutput`](avassetreaderoutput.md) — An abstract class that defines the interface to read media samples from an asset reader.
- [`AVAssetReaderTrackOutput`](avassetreadertrackoutput.md) — An object that reads media data from a single track of an asset.
- [`AVAssetReaderAudioMixOutput`](avassetreaderaudiomixoutput.md) — An object that reads audio samples that result from mixing audio from one or more tracks.
- [`AVAssetReaderVideoCompositionOutput`](avassetreadervideocompositionoutput.md) — An object that reads composited video frames from one or more tracks of an asset.
- [`AVAssetReaderSampleReferenceOutput`](avassetreadersamplereferenceoutput.md) — An object that reads sample references from an asset track.
