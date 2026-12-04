---
title: "AVAssetReaderVideoCompositionOutput"
path: /documentation/avfoundation/avassetreadervideocompositionoutput
url: https://developer.apple.com/documentation/avfoundation/avassetreadervideocompositionoutput
kind: class
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# AVAssetReaderVideoCompositionOutput

*Class*

An object that reads composited video frames from one or more tracks of an asset.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAssetReaderVideoCompositionOutput
```

## Topics

### Creating a video composition output

- [`init(videoTracks:videoSettings:)`](avassetreadervideocompositionoutput/init(videotracks_videosettings_)~7a67e9.md) — Creates an object that reads composited video frames from the specified video tracks.

### Configuring video settings

- [`videoComposition`](avassetreadervideocompositionoutput/videocomposition.md) — The video composition to use for the output.
- [`customVideoCompositor`](avassetreadervideocompositionoutput/customvideocompositor.md) — A custom video compositor for the output.

### Inspecting an output

- [`videoTracks`](avassetreadervideocompositionoutput/videotracks.md) — The tracks from which the output reads the composited video.
- [`videoSettings`](avassetreadervideocompositionoutput/videosettings.md) — The video settings that the output uses.

## Relationships

### Inherits From

- [`AVAssetReaderOutput`](avassetreaderoutput.md) — An abstract class that defines the interface to read media samples from an asset reader.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Media reading

- [Reading multiview 3D video files](reading-multiview-3d-video-files.md) — Render single images for the left eye and right eye from a multiview High Efficiency Video Coding format file by reading individual video frames.
- [`AVAssetReader`](avassetreader.md) — An object that reads media data from an asset.
- [`AVAssetReaderOutput`](avassetreaderoutput.md) — An abstract class that defines the interface to read media samples from an asset reader.
- [`AVAssetReaderTrackOutput`](avassetreadertrackoutput.md) — An object that reads media data from a single track of an asset.
- [`AVAssetReaderAudioMixOutput`](avassetreaderaudiomixoutput.md) — An object that reads audio samples that result from mixing audio from one or more tracks.
- [`AVAssetReaderSampleReferenceOutput`](avassetreadersamplereferenceoutput.md) — An object that reads sample references from an asset track.
- [`AVAssetReaderOutputMetadataAdaptor`](avassetreaderoutputmetadataadaptor.md) — An object that creates timed metadata group objects for an asset track. *(deprecated)*
