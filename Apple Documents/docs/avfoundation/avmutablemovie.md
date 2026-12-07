---
title: "AVMutableMovie"
path: /documentation/avfoundation/avmutablemovie
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie
kind: class
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# AVMutableMovie

*Class*

A mutable object that represents an audiovisual container that conforms to the QuickTime movie file format or a related format like MPEG-4.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
class AVMutableMovie
```

## Overview

This class is a mutable subclass of [`AVMovie`](avmovie.md) that provides methods that support movie editing. For example, you can use a mutable movie to copy media data from one track and paste it into another. You can also use this object to create track references from one track to another (for example, to set one track as a chapter track of another track). To perform editing operations on individual tracks, use the associated classes [`AVMovieTrack`](avmovietrack.md) and [`AVMutableMovieTrack`](avmutablemovietrack.md).

You use movie objects only when operating on format-specific features of a QuickTime or ISO base media file. You typically don’t use these classes to open and play QuickTime movie files or ISO base media files. Instead, you use [`AVURLAsset`](avurlasset.md) and [`AVPlayerItem`](avplayeritem.md).

When performing media insertions, a movie interleaves media data from tracks in the source asset to optimize the movie file for playback. However, performing a series of media insertions may result in a movie file that’s not optimally interleaved. You can optimize a movie file for playback by exporting it with an [`AVAssetExportSession`](avassetexportsession.md) object using the export preset [`AVAssetExportPresetPassthrough`](avassetexportpresetpassthrough.md), and setting the [`shouldOptimizeForNetworkUse`](avassetexportsession/shouldoptimizefornetworkuse.md) property value to [`true`](../swift/true.md).

## Topics

### Creating a movie

- [`init(url:options:error:)`](avmutablemovie/init(url_options_error_)-8rnnj~b40fad.md) — Creates a mutable movie object from a movie header stored in a QuickTime movie file of ISO base media file.
- [`init(data:options:error:)`](avmutablemovie/init(data_options_error_)~951479.md) — Creates a mutable movie object from a movie stored in a data object.
- [`init(settingsFrom:options:)`](avmutablemovie/init(settingsfrom_options_)~3a30e2.md) — Creates a mutable movie object without tracks.

### Configuring a movie

- [`isModified`](avmutablemovie/ismodified.md) — A Boolean value that indicates whether the movie is in a modified state.
- [`timescale`](avmutablemovie/timescale.md) — The time scale of the movie.
- [`interleavingPeriod`](avmutablemovie/interleavingperiod.md) — A time period indicating the duration for interleaving runs of samples for each track.
- [`defaultMediaDataStorage`](avmutablemovie/defaultmediadatastorage.md) — The default storage container for media data that you add to a movie.

### Loading tracks

- [`tracks`](avpartialasyncproperty/tracks-2lj40.md) — The tracks that a movie contains.
- [`loadTrack(withTrackID:completionHandler:)`](avmutablemovie/loadtrack(withtrackid_completionhandler_)~23e90d.md) — Loads a track that contains the specified identifier.
- [`loadTracks(withMediaType:completionHandler:)`](avmutablemovie/loadtracks(withmediatype_completionhandler_)~81905a.md) — Loads tracks that contain media of a specified type.
- [`loadTracks(withMediaCharacteristic:completionHandler:)`](avmutablemovie/loadtracks(withmediacharacteristic_completionhandler_)~507fa0.md) — Loads tracks that contain media of a specified characteristic.

### Accessing tracks

- [`tracks`](avmutablemovie/tracks.md) — The tracks that a movie contains.
- [`track(withTrackID:)`](avmutablemovie/track(withtrackid_)~8a9e8c.md) — Retrieves a track in the movie that contains the specified identifier.
- [`tracks(withMediaType:)`](avmutablemovie/tracks(withmediatype_)~338d90.md) — Retrieves tracks in the movie that present media of the specified type.
- [`tracks(withMediaCharacteristic:)`](avmutablemovie/tracks(withmediacharacteristic_)~604357.md) — Retrieve tracks in the movie that present media of the specified characteristic.
- [`unusedTrackID()`](avmutablemovie/unusedtrackid().md) — Returns an identifier that no other tracks in the asset use.

### Accessing track groups

- [`trackGroups`](avmutablemovie/trackgroups.md) — The track groups an asset contains.

### Managing tracks

- [`mutableTrack(compatibleWith:)`](avmutablemovie/mutabletrack(compatiblewith_)~0750f8.md) — Provides a reference to a track from a mutable movie into which you can insert any time range.
- [`addMutableTrack(withMediaType:copySettingsFrom:options:)`](avmutablemovie/addmutabletrack(withmediatype_copysettingsfrom_options_)~b0dda6.md) — Adds an empty track to the target movie.
- [`addMutableTracksCopyingSettings(from:options:)`](avmutablemovie/addmutabletrackscopyingsettings(from_options_)~eac4f2.md) — Adds one or more empty tracks to the target movie and copies the track settings from the source tracks.
- [`removeTrack(_:)`](avmutablemovie/removetrack(__)~a718e4.md) — Removes the specified track from the target movie.

### Managing time ranges

- [`insertEmptyTimeRange(_:)`](avmutablemovie/insertemptytimerange(__)~337067.md) — Adds an empty time range to a movie.
- [`insertTimeRange(_:of:at:copySampleData:)`](avmutablemovie/inserttimerange(__of_at_copysampledata_)~4540ce.md) — Inserts all of the tracks in a specified time range of an asset into a movie.
- [`scale(_:toDuration:)`](avmutablemovie/scale(__toduration_)~1d4dab.md) — Changes the duration of a time range in a movie.
- [`removeTimeRange(_:)`](avmutablemovie/removetimerange(__)~99e34c.md) — Removes the specified time range from a movie.

### Accessing duration and timing

- [`duration`](avmutablemovie/duration.md) — A time value that indicates the asset’s duration.
- [`providesPreciseDurationAndTiming`](avmutablemovie/providesprecisedurationandtiming.md) — A Boolean value that indicates whether the asset provides precise duration and timing.
- [`minimumTimeOffsetFromLive`](avmutablemovie/minimumtimeoffsetfromlive.md) — A time value that indicates how closely playback follows the latest live stream content.

### Accessing metadata

- [`metadata`](avmutablemovie/metadata.md) — An array of metadata items for all metadata identifiers for which a value is available.
- [`commonMetadata`](avmutablemovie/commonmetadata.md) — The metadata items an asset contains for common metadata identifiers that provide a value.
- [`availableMetadataFormats`](avmutablemovie/availablemetadataformats.md) — The metadata formats this asset contains.
- [`metadata(forFormat:)`](avmutablemovie/metadata(forformat_)~5ca7e9.md) — Returns an array of metadata items from the container with the specified format.
- [`creationDate`](avmutablemovie/creationdate.md) — A metadata item that indicates the asset’s creation date.
- [`lyrics`](avmutablemovie/lyrics.md) — The lyrics of the asset in a language suitable for the current locale.

### Determining suitability

- [`isPlayable`](avmutablemovie/isplayable.md) — A Boolean value that indicates whether the asset has playable content.
- [`isReadable`](avmutablemovie/isreadable.md) — A Boolean value that indicates whether you can extract the asset’s media data using an asset reader.
- [`isExportable`](avmutablemovie/isexportable.md) — A Boolean value that indicates whether you can export this asset using an export session.
- [`isComposable`](avmutablemovie/iscomposable.md) — A Boolean value that indicates whether you can use the asset as a segment of a composition track.
- [`isCompatibleWithAirPlayVideo`](avmutablemovie/iscompatiblewithairplayvideo.md) — A Boolean value that indicates whether the asset is compatible with AirPlay Video.
- [`isCompatibleWithSavedPhotosAlbum`](avmutablemovie/iscompatiblewithsavedphotosalbum.md) — A Boolean value that indicates whether you can write the composition to the Saved Photos album.

### Inspecting preferences

- [`preferredRate`](avmutablemovie/preferredrate.md) — The asset’s rate preference for playing its media.
- [`preferredVolume`](avmutablemovie/preferredvolume.md) — The asset’s volume preference for playing its audible media.
- [`preferredTransform`](avmutablemovie/preferredtransform.md) — The asset’s transform preference to apply to its visual content during presentation or processing.
- [`preferredMediaSelection`](avmutablemovie/preferredmediaselection.md) — The default media selections for this asset’s media selection groups.

### Accessing media selections

- [`allMediaSelections`](avmutablemovie/allmediaselections.md) — The array of available media selections for this asset.
- [`availableMediaCharacteristicsWithMediaSelectionOptions`](avmutablemovie/availablemediacharacteristicswithmediaselectionoptions.md) — An array of media characteristics for which a media selection option is available.
- [`mediaSelectionGroup(forMediaCharacteristic:)`](avmutablemovie/mediaselectiongroup(formediacharacteristic_)~de9784.md) — Returns a media selection group that contains one or more options with the specified media characteristic.

### Accessing chapter metadata

- [`availableChapterLocales`](avmutablemovie/availablechapterlocales.md) — The locales of the asset’s chapter metadata.
- [`chapterMetadataGroups(bestMatchingPreferredLanguages:)`](avmutablemovie/chaptermetadatagroups(bestmatchingpreferredlanguages_)~725f81.md) — Returns an array of chapters with a locale that best matches the list of preferred languages.
- [`chapterMetadataGroups(withTitleLocale:containingItemsWithCommonKeys:)`](avmutablemovie/chaptermetadatagroups(withtitlelocale_containingitemswithcommonkeys_)~46c6f5.md) — Returns an array of chapters that contain the specified title locale and common keys.

### Determining content protections

- [`hasProtectedContent`](avmutablemovie/hasprotectedcontent.md) — A Boolean value that indicates whether the asset contains protected content.

### Determining fragment support

- [`canContainFragments`](avmutablemovie/cancontainfragments.md) — A Boolean value that indicates whether you can extend the asset by fragments.
- [`containsFragments`](avmutablemovie/containsfragments.md) — A Boolean value that indicates whether at least one movie fragment extends the asset.
- [`overallDurationHint`](avmutablemovie/overalldurationhint.md) — The total duration of fragments that currently exist, or may exist in the future.

### Initializers

- [`init(URL:options:error:)`](avmutablemovie/init(url_options_error_)-1scrb~97c279.md)
- [`init(URL:options:error:)`](avmutablemovie/init(url_options_error_)-9is91~9a70b2.md)
- [`init(data:options:)`](avmutablemovie/init(data_options_)~d4c873.md)
- [`init(settingsFromMovie:options:)`](avmutablemovie/init(settingsfrommovie_options_)-1soot~747e46.md)
- [`init(settingsFromMovie:options:)`](avmutablemovie/init(settingsfrommovie_options_)-6p8zv~953fa7.md)

## Relationships

### Inherits From

- [`AVMovie`](avmovie.md) — An object that represents an audiovisual container that conforms to the QuickTime movie file format or a related format like MPEG-4.

### Conforms To

- [`AVAsynchronousKeyValueLoading`](avasynchronouskeyvalueloading.md) — A protocol that defines the interface to load media data asynchronously.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](../foundation/nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Mutable movies

- [`AVMutableMovieTrack`](avmutablemovietrack.md) — A mutable track that conforms to the QuickTime or ISO base media file format.
