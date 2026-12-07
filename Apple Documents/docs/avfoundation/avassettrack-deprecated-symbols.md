---
title: "Deprecated symbols"
path: /documentation/avfoundation/avassettrack-deprecated-symbols
url: https://developer.apple.com/documentation/avfoundation/avassettrack-deprecated-symbols
kind: collectionGroup
module: AVFoundation
---

# Deprecated symbols

*API Collection*

Review unsupported symbols and their replacements.

## Overview

[`AVAssetTrack`](avassettrack.md) doesn’t support using its synchronous property accessors that can block the calling thread. Instead, use the [`load(_:isolation:)`](avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to load [`AVAsyncProperty`](avasyncproperty.md) values asynchronously.

## Topics

### Accessing track information

- [`formatDescriptions`](avassettrack/formatdescriptions.md) — The format descriptions of the media samples that a track references. *(deprecated)*
- [`isPlayable`](avassettrack/isplayable.md) — A Boolean value that indicates whether the track is playable in the current environment. *(deprecated)*
- [`isDecodable`](avassettrack/isdecodable.md) — A Boolean value that indicates whether the track is decodable in the current environment. *(deprecated)*
- [`isEnabled`](avassettrack/isenabled.md) — A Boolean value that indicates whether the track’s container enables it. *(deprecated)*
- [`isSelfContained`](avassettrack/isselfcontained.md) — A Boolean value that indicates whether this track references sample data only within its container file. *(deprecated)*
- [`totalSampleDataLength`](avassettrack/totalsampledatalength.md) — The total number of bytes of sample data the track requires. *(deprecated)*
- [`hasMediaCharacteristic(_:)`](avassettrack/hasmediacharacteristic(__)~a3f21a.md) — Returns a Boolean value that indicates whether the track references media with the specified media characteristic. *(deprecated)*

### Accessing temporal information

- [`timeRange`](avassettrack/timerange.md) — The time range of the track within the overall timeline of the asset. *(deprecated)*
- [`naturalTimeScale`](avassettrack/naturaltimescale.md) — The natural time scale of the media that a track references. *(deprecated)*
- [`estimatedDataRate`](avassettrack/estimateddatarate.md) — The estimated data rate, in bits per second, of the media that the track references. *(deprecated)*

### Accessing language support

- [`languageCode`](avassettrack/languagecode.md) — The language code of the track. *(deprecated)*
- [`extendedLanguageTag`](avassettrack/extendedlanguagetag.md) — The language tag of the track. *(deprecated)*

### Accessing visual characteristics

- [`naturalSize`](avassettrack/naturalsize.md) — The natural dimensions of the media data that the track references. *(deprecated)*
- [`preferredTransform`](avassettrack/preferredtransform.md) — The track’s transform preference to apply to its visual content during presentation or processing. *(deprecated)*

### Accessing audible characteristics

- [`preferredVolume`](avassettrack/preferredvolume.md) — The track’s volume preference for playing its audible media. *(deprecated)*
- [`hasAudioSampleDependencies`](avassettrack/hasaudiosampledependencies.md) — A Boolean value that indicates whether the track has sample dependencies. *(deprecated)*

### Accessing frame-based characteristics

- [`nominalFrameRate`](avassettrack/nominalframerate.md) — The frame rate of the track, in frames per second. *(deprecated)*
- [`minFrameDuration`](avassettrack/minframeduration.md) — The minimum duration of the track’s frames. *(deprecated)*
- [`requiresFrameReordering`](avassettrack/requiresframereordering.md) — A Boolean value that indicates whether samples in the track may have different presentation and decode timestamps. *(deprecated)*

### Accessing metadata

- [`metadata`](avassettrack/metadata.md) — An array of metadata items for all metadata identifiers that have a value. *(deprecated)*
- [`commonMetadata`](avassettrack/commonmetadata.md) — An array of metadata items for all common metadata keys that have a value. *(deprecated)*
- [`availableMetadataFormats`](avassettrack/availablemetadataformats.md) — An array of metadata formats available for the track. *(deprecated)*
- [`metadata(forFormat:)`](avassettrack/metadata(forformat_)~5ca7e9.md) — Returns metadata items that a track contains for the specified format. *(deprecated)*

### Accessing track segments

- [`segments`](avassettrack/segments.md) — The time mappings from the track’s media samples to its timeline. *(deprecated)*
- [`segment(forTrackTime:)`](avassettrack/segment(fortracktime_)~b5c7f8.md) — Retrieves a segment with a target time range that contains, or is closest to, the specified track time. *(deprecated)*
- [`samplePresentationTime(forTrackTime:)`](avassettrack/samplepresentationtime(fortracktime_)~d48de7.md) — Maps the specified track time through the appropriate time mapping and returns the resulting sample presentation time. *(deprecated)*

### Accessing track associations

- [`availableTrackAssociationTypes`](avassettrack/availabletrackassociationtypes.md) — An array of association types that the track uses to associate with other tracks. *(deprecated)*
- [`associatedTracks(ofType:)`](avassettrack/associatedtracks(oftype_)~a83fb3.md) — Returns an array of associated tracks that have the specified association type. *(deprecated)*

### Creating sample cursors

- [`canProvideSampleCursors`](avassettrack/canprovidesamplecursors.md) — A Boolean value that indicates whether the track can provide instances of sample cursors to traverse its media samples and discover information. *(deprecated)*
