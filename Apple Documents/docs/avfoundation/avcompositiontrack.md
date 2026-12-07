---
title: "AVCompositionTrack"
path: /documentation/avfoundation/avcompositiontrack
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrack
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVCompositionTrack

*Class*

A track in a composition that presents media of a uniform type.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVCompositionTrack
```

## Overview

This object provides an immutable composition track. The framework also provides a mutable subclass, [`AVMutableCompositionTrack`](avmutablecompositiontrack.md).

## Topics

### Accessing track information

- [`isPlayable`](avcompositiontrack/isplayable.md) — A Boolean value that indicates whether the track is playable in the current environment.
- [`isDecodable`](avcompositiontrack/isdecodable.md) — A Boolean value that indicates whether the track is decodable in the current environment.
- [`isEnabled`](avcompositiontrack/isenabled.md) — A Boolean value that indicates whether the track’s container enables it.
- [`isSelfContained`](avcompositiontrack/isselfcontained.md) — A Boolean value that indicates whether this track references sample data only within its container file.
- [`totalSampleDataLength`](avcompositiontrack/totalsampledatalength.md) — The total number of bytes of sample data the track requires.
- [`hasMediaCharacteristic(_:)`](avcompositiontrack/hasmediacharacteristic(__)~a3f21a.md) — Returns a Boolean value that indicates whether the track references media with the specified media characteristic.

### Accessing temporal information

- [`timeRange`](avcompositiontrack/timerange.md) — The time range of the track within the overall timeline of the asset.
- [`naturalTimeScale`](avcompositiontrack/naturaltimescale.md) — The natural time scale of the media that a track references.
- [`estimatedDataRate`](avcompositiontrack/estimateddatarate.md) — The estimated data rate, in bits per second, of the media that the track references.
- [`samplePresentationTime(forTrackTime:)`](avcompositiontrack/samplepresentationtime(fortracktime_)~d48de7.md) — Maps the specified track time through the appropriate time mapping and returns the resulting sample presentation time.

### Accessing language support

- [`languageCode`](avcompositiontrack/languagecode.md) — The language code of the track.
- [`extendedLanguageTag`](avcompositiontrack/extendedlanguagetag.md) — The language tag of the track.

### Managing format descriptions

- [`formatDescriptions`](avcompositiontrack/formatdescriptions.md) — The format descriptions of the media samples that a track references.
- [`formatDescriptionReplacements`](avcompositiontrack/formatdescriptionreplacements.md) — The replacement format descriptions.
- [`AVCompositionTrackFormatDescriptionReplacement`](avcompositiontrackformatdescriptionreplacement.md) — An object that represents a format description and its replacement.

### Accessing visual characteristics

- [`naturalSize`](avcompositiontrack/naturalsize.md) — The natural dimensions of the media data that the track references.
- [`preferredTransform`](avcompositiontrack/preferredtransform.md) — The track’s transform preference to apply to its visual content during presentation or processing.

### Accessing audible characteristics

- [`preferredVolume`](avcompositiontrack/preferredvolume.md) — The track’s volume preference for playing its audible media.
- [`hasAudioSampleDependencies`](avcompositiontrack/hasaudiosampledependencies.md) — A Boolean value that indicates whether the track has sample dependencies.

### Accessing frame-based characteristics

- [`nominalFrameRate`](avcompositiontrack/nominalframerate.md) — The frame rate of the track, in frames per second.
- [`minFrameDuration`](avcompositiontrack/minframeduration.md) — The minimum duration of the track’s frames.
- [`requiresFrameReordering`](avcompositiontrack/requiresframereordering.md) — A Boolean value that indicates whether samples in the track may have different presentation and decode timestamps.

### Accessing metadata

- [`metadata`](avcompositiontrack/metadata.md) — An array of metadata items for all metadata identifiers that have a value.
- [`commonMetadata`](avcompositiontrack/commonmetadata.md) — An array of metadata items for all common metadata keys that have a value.
- [`availableMetadataFormats`](avcompositiontrack/availablemetadataformats.md) — An array of metadata formats available for the track.
- [`metadata(forFormat:)`](avcompositiontrack/metadata(forformat_)~5ca7e9.md) — Returns metadata items that a track contains for the specified format.

### Accessing track segments

- [`segments`](avcompositiontrack/segments.md) — The time mappings from the track’s media samples to its timeline.
- [`segment(forTrackTime:)`](avcompositiontrack/segment(fortracktime_)~b5c7f8.md) — Returns a segment whose target time range contains, or is closest to, the specified track time.

### Accessing track associations

- [`availableTrackAssociationTypes`](avcompositiontrack/availabletrackassociationtypes.md) — An array of association types that the track uses to associate with other tracks.
- [`associatedTracks(ofType:)`](avcompositiontrack/associatedtracks(oftype_)~a83fb3.md) — Returns an array of associated tracks that have the specified association type.

### Determining sample cursor support

- [`canProvideSampleCursors`](avcompositiontrack/canprovidesamplecursors.md) — A Boolean value that indicates whether the track can provide instances of sample cursors to traverse its media samples and discover information.

## Relationships

### Inherits From

- [`AVAssetTrack`](avassettrack.md) — An object that models a track of media that an asset contains.

### Inherited By

- [`AVMutableCompositionTrack`](avmutablecompositiontrack.md) — A mutable track in a composition that you use to insert, remove, and scale track segments without affecting their low-level representation.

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

### Compositions

- [`AVComposition`](avcomposition.md) — An object that combines and arranges media from multiple assets into a single composite asset that you can play or process.
- [`AVCompositionTrackSegment`](avcompositiontracksegment.md) — A track segment that maps a time from the source media track to the composition track.
