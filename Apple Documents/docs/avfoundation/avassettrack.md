---
title: "AVAssetTrack"
path: /documentation/avfoundation/avassettrack
url: https://developer.apple.com/documentation/avfoundation/avassettrack
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVAssetTrack

*Class*

An object that models a track of media that an asset contains.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVAssetTrack
```

## Mentioned in

- [Loading media data asynchronously](loading-media-data-asynchronously.md)
- [Tagging media with video color information](tagging-media-with-video-color-information.md)

## Overview

An asset contains one or more tracks of media that the framework models using the [`AVAssetTrack`](avassettrack.md) class. A track object holds the uniformly typed media that an asset provides such as audio, video, or closed captions.

A track, like its containing [`AVAsset`](avasset.md), doesn’t load all of its media upon creation. Instead, it defers loading its data until you perform an operation that requires it. Because loading the data can take time, an asset track adopts the [`AVAsynchronousKeyValueLoading`](avasynchronouskeyvalueloading.md) protocol so you can load its property values asynchronously by calling the [`load(_:isolation:)`](avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method.

## Topics

### Identifying an asset track

- [`trackID`](avassettrack/trackid.md) — The persistent unique identifier for this track.
- [`mediaType`](avassettrack/mediatype.md) — The type of media that a track presents.
- [`asset`](avassettrack/asset.md) — The asset object that contains this track.

### Loading track information

- [`formatDescriptions`](avpartialasyncproperty/formatdescriptions.md) — The format descriptions of the media samples that a track references.
- [`isPlayable`](avpartialasyncproperty/isplayable-6txa5.md) — A Boolean value that indicates whether the track is playable in the current environment.
- [`isDecodable`](avpartialasyncproperty/isdecodable.md) — A Boolean value that indicates whether the track is decodable in the current environment.
- [`isEnabled`](avpartialasyncproperty/isenabled.md) — A Boolean value that indicates whether the track is in an enabled state.
- [`isSelfContained`](avpartialasyncproperty/isselfcontained.md) — A Boolean value that indicates whether the track references sample data only within its container file.
- [`totalSampleDataLength`](avpartialasyncproperty/totalsampledatalength.md) — The total number of bytes of sample data the track requires.
- [`mediaCharacteristics`](avpartialasyncproperty/mediacharacteristics.md) — The media characteristics for the track.

### Loading temporal information

- [`timeRange`](avpartialasyncproperty/timerange.md) — The time range of the track within the overall timeline of the asset.
- [`naturalTimeScale`](avpartialasyncproperty/naturaltimescale.md) — The natural time scale of the media that a track references.
- [`estimatedDataRate`](avpartialasyncproperty/estimateddatarate.md) — The estimated data rate, in bits per second, of the media that the track references.

### Loading language support

- [`languageCode`](avpartialasyncproperty/languagecode.md) — The language code of the track.
- [`extendedLanguageTag`](avpartialasyncproperty/extendedlanguagetag.md) — The language tag of the track.

### Loading visual characteristics

- [`naturalSize`](avpartialasyncproperty/naturalsize.md) — The natural dimensions of the media data that the track references.
- [`preferredTransform`](avpartialasyncproperty/preferredtransform-90jdn.md) — The track’s transform preference to apply to its visual content during presentation or processing.

### Loading audible characteristics

- [`preferredVolume`](avpartialasyncproperty/preferredvolume-8q2yt.md) — The track’s volume preference for playing its audible media.
- [`hasAudioSampleDependencies`](avpartialasyncproperty/hasaudiosampledependencies.md) — A Boolean value that indicates whether the track has sample dependencies.

### Loading frame-based characteristics

- [`nominalFrameRate`](avpartialasyncproperty/nominalframerate.md) — The frame rate of the track, in frames per second.
- [`minFrameDuration`](avpartialasyncproperty/minframeduration.md) — The minimum duration of the track’s frames.
- [`requiresFrameReordering`](avpartialasyncproperty/requiresframereordering.md) — A Boolean value that indicates whether samples in the track may have different presentation and decode timestamps.

### Loading metadata

- [`metadata`](avpartialasyncproperty/metadata-6e14c.md) — An array of metadata items for all metadata identifiers that have a value.
- [`commonMetadata`](avpartialasyncproperty/commonmetadata-73m58.md) — An array of metadata items for all common metadata keys that have a value.
- [`availableMetadataFormats`](avpartialasyncproperty/availablemetadataformats-5p9xg.md) — An array of metadata formats available for the track.
- [`loadMetadata(for:completionHandler:)`](avassettrack/loadmetadata(for_completionhandler_)~44ee51.md) — Loads metadata items that a track contains for the specified format.

### Loading track segments

- [`segments`](avpartialasyncproperty/segments.md) — The time mappings from the track’s media samples to its timeline.
- [`loadSegment(forTrackTime:completionHandler:)`](avassettrack/loadsegment(fortracktime_completionhandler_)~2dcdd0.md) — Loads a segment with a target time range that contains, or is closest to, the specified track time.
- [`loadSamplePresentationTime(forTrackTime:completionHandler:)`](avassettrack/loadsamplepresentationtime(fortracktime_completionhandler_)~816b35.md) — Loads a sample presentation time that maps to the specified track time.
- [`AVAssetTrackSegment`](avassettracksegment.md) — An object that represents a time range segment of an asset track.

### Loading track associations

- [`availableTrackAssociationTypes`](avpartialasyncproperty/availabletrackassociationtypes.md) — An array of association types that the track uses to associate with other tracks.
- [`loadAssociatedTracks(ofType:completionHandler:)`](avassettrack/loadassociatedtracks(oftype_completionhandler_)~15edd0.md) — Loads associated tracks that have the specified association type.

### Creating sample cursors

- [`makeSampleCursor(presentationTimeStamp:)`](avassettrack/makesamplecursor(presentationtimestamp_)~71583f.md) — Creates a sample cursor and positions it at or near the specified presentation timestamp.
- [`makeSampleCursorAtFirstSampleInDecodeOrder()`](avassettrack/makesamplecursoratfirstsampleindecodeorder().md) — Creates a sample cursor and positions it at the track’s first media sample in decode order.
- [`makeSampleCursorAtLastSampleInDecodeOrder()`](avassettrack/makesamplecursoratlastsampleindecodeorder().md) — Creates a sample cursor and positions it at the track’s last media sample in decode order.

### Deprecated

- [Deprecated symbols](avassettrack-deprecated-symbols.md) — Review unsupported symbols and their replacements.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVCompositionTrack`](avcompositiontrack.md) — A track in a composition that presents media of a uniform type.
- [`AVFragmentedAssetTrack`](avfragmentedassettrack.md) — An object that provides the track-level interface to inspect a fragmented asset’s media tracks.
- [`AVMovieTrack`](avmovietrack.md) — A track in a movie that conforms to the QuickTime or ISO base media file format.

### Conforms To

- [`AVAsynchronousKeyValueLoading`](avasynchronouskeyvalueloading.md) — A protocol that defines the interface to load media data asynchronously.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Assets

- [`AVAsset`](avasset.md) — An object that models timed audiovisual media.
- [`AVURLAsset`](avurlasset.md) — An asset that represents media at a local or remote URL.
- [`AVAssetTrackSegment`](avassettracksegment.md) — An object that represents a time range segment of an asset track.
- [`AVAssetTrackGroup`](avassettrackgroup.md) — A group of related tracks in an asset.
