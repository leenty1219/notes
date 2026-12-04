---
title: "AVAssetReaderSampleReferenceOutput"
path: /documentation/avfoundation/avassetreadersamplereferenceoutput
url: https://developer.apple.com/documentation/avfoundation/avassetreadersamplereferenceoutput
kind: class
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAssetReaderSampleReferenceOutput

*Class*

An object that reads sample references from an asset track.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAssetReaderSampleReferenceOutput
```

## Overview

Apps can extract information about the location of samples in a track — the file URL and offset — by adding an instance of this class to an asset reader. Read the [`kCMSampleBufferAttachmentKey_SampleReferenceURL`](../coremedia/kcmsamplebufferattachmentkey_samplereferenceurl.md) and [`kCMSampleBufferAttachmentKey_SampleReferenceByteOffset`](../coremedia/kcmsamplebufferattachmentkey_samplereferencebyteoffset.md) attachments on the extracted sample buffers to get the location of the sample data.

You can also append sample buffers that you extract using this class to an [`AVAssetWriterInput`](avassetwriterinput.md) instance to create movie tracks that aren’t self-contained and reference data in the original file instead. To write tracks that aren’t self-contained, use instances of [`AVAssetWriter`](avassetwriter.md) that you configure to write files of type [`mov`](avfiletype/mov.md).

Because this output doesn’t return sample data, it ignores the value of the [`alwaysCopiesSampleData`](avassetreaderoutput/alwayscopiessampledata.md) property.

## Topics

### Creating a sample reference output

- [`init(track:)`](avassetreadersamplereferenceoutput/init(track_)~e047c9.md) — Creates an object that supplies sample references.

### Inspecting the track

- [`track`](avassetreadersamplereferenceoutput/track.md) — The track from which the output reads sample references.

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
- [`AVAssetReaderVideoCompositionOutput`](avassetreadervideocompositionoutput.md) — An object that reads composited video frames from one or more tracks of an asset.
- [`AVAssetReaderOutputMetadataAdaptor`](avassetreaderoutputmetadataadaptor.md) — An object that creates timed metadata group objects for an asset track. *(deprecated)*
