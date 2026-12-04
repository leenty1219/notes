---
title: "Deprecated symbols"
path: /documentation/avfoundation/avasset-deprecated-symbols
url: https://developer.apple.com/documentation/avfoundation/avasset-deprecated-symbols
kind: collectionGroup
module: AVFoundation
---

# Deprecated symbols

*API Collection*

Review unsupported symbols and their replacements.

## Overview

[`AVAsset`](avasset.md) doesn’t support using its synchronous property accessors that can block the calling thread. Instead, use the [`load(_:isolation:)`](avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to load [`AVAsyncProperty`](avasyncproperty.md) values asynchronously.

## Topics

### Accessing duration and timing

- [`duration`](avasset/duration.md) — A time value that indicates the asset’s duration. *(deprecated)*
- [`providesPreciseDurationAndTiming`](avasset/providesprecisedurationandtiming.md) — A Boolean value that indicates whether the asset provides precise duration and timing. *(deprecated)*
- [`minimumTimeOffsetFromLive`](avasset/minimumtimeoffsetfromlive.md) — A time value that indicates how closely playback follows the latest live stream content. *(deprecated)*

### Accessing tracks

- [`tracks`](avasset/tracks.md) — The tracks an asset contains. *(deprecated)*
- [`track(withTrackID:)`](avasset/track(withtrackid_)~8a9e8c.md) — Returns a track that contains the specified identifier. *(deprecated)*
- [`tracks(withMediaType:)`](avasset/tracks(withmediatype_)~338d90.md) — Returns tracks that contain media of a specified type. *(deprecated)*
- [`tracks(withMediaCharacteristic:)`](avasset/tracks(withmediacharacteristic_)~604357.md) — Returns an array of asset tracks matching the specified media characteristic. *(deprecated)*
- [`unusedTrackID()`](avasset/unusedtrackid().md) — Returns an identifier that no other tracks in the asset use. *(deprecated)*

### Accessing track groups

- [`trackGroups`](avasset/trackgroups.md) — The track groups an asset contains. *(deprecated)*

### Accessing metadata

- [`metadata`](avasset/metadata.md) — An array of metadata items for all metadata identifiers for which a value is available. *(deprecated)*
- [`commonMetadata`](avasset/commonmetadata.md) — The metadata items an asset contains for common metadata identifiers that provide a value. *(deprecated)*
- [`availableMetadataFormats`](avasset/availablemetadataformats.md) — The metadata formats this asset contains. *(deprecated)*
- [`metadata(forFormat:)`](avasset/metadata(forformat_)~5ca7e9.md) — Returns an array of metadata items from the container with the specified format. *(deprecated)*
- [`creationDate`](avasset/creationdate.md) — A metadata item that indicates the asset’s creation date. *(deprecated)*
- [`lyrics`](avasset/lyrics.md) — The lyrics of the asset in a language suitable for the current locale. *(deprecated)*

### Accessing suitability

- [`isPlayable`](avasset/isplayable.md) — A Boolean value that indicates whether the asset has playable content. *(deprecated)*
- [`isExportable`](avasset/isexportable.md) — A Boolean value that indicates whether you can export this asset using an export session. *(deprecated)*
- [`isReadable`](avasset/isreadable.md) — A Boolean value that indicates whether you can extract the asset’s media data using an asset reader. *(deprecated)*
- [`isComposable`](avasset/iscomposable.md) — A Boolean value that indicates whether you can use the asset as a segment of a composition track. *(deprecated)*
- [`isCompatibleWithAirPlayVideo`](avasset/iscompatiblewithairplayvideo.md) — A Boolean value that indicates whether the asset is compatible with AirPlay Video. *(deprecated)*
- [`isCompatibleWithSavedPhotosAlbum`](avasset/iscompatiblewithsavedphotosalbum.md) — A Boolean value that indicates whether you can write the asset to the Saved Photos album. *(deprecated)*

### Accessing asset preferences

- [`preferredRate`](avasset/preferredrate.md) — The asset’s rate preference for playing its media. *(deprecated)*
- [`preferredVolume`](avasset/preferredvolume.md) — The asset’s volume preference for playing its audible media. *(deprecated)*
- [`preferredTransform`](avasset/preferredtransform.md) — The asset’s transform preference to apply to its visual content during presentation or processing. *(deprecated)*
- [`preferredDisplayCriteria`](avasset/preferreddisplaycriteria.md) — The asset’s display mode preference for optimal playback of its content. *(deprecated)*
- [`preferredMediaSelection`](avasset/preferredmediaselection.md) — The default media selections for this asset’s media selection groups. *(deprecated)*

### Accessing media selections

- [`allMediaSelections`](avasset/allmediaselections.md) — The array of available media selections for this asset. *(deprecated)*
- [`availableMediaCharacteristicsWithMediaSelectionOptions`](avasset/availablemediacharacteristicswithmediaselectionoptions.md) — An array of media characteristics for which a media selection option is available. *(deprecated)*
- [`mediaSelectionGroup(forMediaCharacteristic:)`](avasset/mediaselectiongroup(formediacharacteristic_)~de9784.md) — Returns a media selection group that contains one or more options with the specified media characteristic. *(deprecated)*

### Accessing chapter metadata

- [`availableChapterLocales`](avasset/availablechapterlocales.md) — The locales of the asset’s chapter metadata. *(deprecated)*
- [`chapterMetadataGroups(withTitleLocale:containingItemsWithCommonKeys:)`](avasset/chaptermetadatagroups(withtitlelocale_containingitemswithcommonkeys_)~46c6f5.md) — Returns an array of chapters that contain the specified title locale and common keys. *(deprecated)*
- [`chapterMetadataGroups(bestMatchingPreferredLanguages:)`](avasset/chaptermetadatagroups(bestmatchingpreferredlanguages_)~725f81.md) — Returns an array of chapters with a locale that best matches the list of preferred languages. *(deprecated)*

### Accessing content protections

- [`hasProtectedContent`](avasset/hasprotectedcontent.md) — A Boolean value that indicates whether the asset contains protected content. *(deprecated)*

### Accessing fragment support

- [`canContainFragments`](avasset/cancontainfragments.md) — A Boolean value that indicates whether you can extend the asset by fragments. *(deprecated)*
- [`containsFragments`](avasset/containsfragments.md) — A Boolean value that indicates whether at least one movie fragment extends the asset. *(deprecated)*
- [`overallDurationHint`](avasset/overalldurationhint.md) — The total duration of fragments that currently exist, or may exist in the future. *(deprecated)*

### Inspecting visual attributes

- [`naturalSize`](avasset/naturalsize.md) — The encoded or authored size of the visual portion of the asset. *(deprecated)*
