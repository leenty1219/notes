---
title: "AVAsynchronousKeyValueLoading"
path: /documentation/avfoundation/avasynchronouskeyvalueloading
url: https://developer.apple.com/documentation/avfoundation/avasynchronouskeyvalueloading
kind: protocol
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAsynchronousKeyValueLoading

*Protocol*

A protocol that defines the interface to load media data asynchronously.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol AVAsynchronousKeyValueLoading
```

## Mentioned in

- [Loading media data asynchronously](loading-media-data-asynchronously.md)

## Overview

Loading media data takes an amount of time that depends on factors including the media’s size, location, device capabilities, network conditions, and so on. To optimize performance, [`AVAsset`](avasset.md) defers loading its media data until you query its properties or perform an operation that requires it. This means that performing these actions from a synchronous context would block the calling thread for an unknown amount of time, which would result in a poor user experience, and may even cause your app to crash. For this reason, you must load media data asynchronously.

Call the asynchronous [`load(_:isolation:)`](avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the values of media properties, or determine the loaded status of a property by calling the [`status(of:)`](avasynchronouskeyvalueloading/status(of_)~0c5c7e.md) method. See [Loading media data asynchronously](loading-media-data-asynchronously.md) for more information.

## Topics

### Loading property values

- [`load(_:isolation:)`](avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) — Loads a property asynchronously and returns the value.
- [`load(_:_:_:isolation:)`](avasynchronouskeyvalueloading/load(______isolation_)~9796b0.md) — Loads two or more properties asynchronously and returns the values.

### Determining the loaded status

- [`status(of:)`](avasynchronouskeyvalueloading/status(of_)~0c5c7e.md) — Returns a value that indicates the loaded status of a property.

### Deprecated

- [Deprecated symbols](avasynchronouskeyvalueloading-deprecated-symbols.md) — Review unsupported symbols and their replacements.
- [`loadValuesAsynchronously(forKeys:completionHandler:)`](avasynchronouskeyvalueloading/loadvaluesasynchronously(forkeys_completionhandler_)~3a41d5.md) — Tells the asset to load the values of all of the specified keys that aren’t already loaded. *(deprecated)*
- [`statusOfValue(forKey:error:)`](avasynchronouskeyvalueloading/statusofvalue(forkey_error_)~c14302.md) — Returns a status that indicates whether a property value is immediately available without blocking the calling thread. *(deprecated)*
- [`AVKeyValueStatus`](avkeyvaluestatus.md) — Values that indicate the loaded status of a property. *(deprecated)*

## Relationships

### Conforming Types

- [`AVAsset`](avasset.md) — An object that models timed audiovisual media.
- [`AVAssetTrack`](avassettrack.md) — An object that models a track of media that an asset contains.
- [`AVComposition`](avcomposition.md) — An object that combines and arranges media from multiple assets into a single composite asset that you can play or process.
- [`AVCompositionTrack`](avcompositiontrack.md) — A track in a composition that presents media of a uniform type.
- [`AVFragmentedAsset`](avfragmentedasset.md) — An asset with a duration that the system can extend without modifying its existing media data.
- [`AVFragmentedAssetTrack`](avfragmentedassettrack.md) — An object that provides the track-level interface to inspect a fragmented asset’s media tracks.
- [`AVFragmentedMovie`](avfragmentedmovie.md) — An object that represents a fragmented movie file.
- [`AVFragmentedMovieTrack`](avfragmentedmovietrack.md) — An object that represents a track in a fragmented movie.
- [`AVMetadataItem`](avmetadataitem.md) — A metadata item for an audiovisual asset or one of its tracks.
- [`AVMovie`](avmovie.md) — An object that represents an audiovisual container that conforms to the QuickTime movie file format or a related format like MPEG-4.
- [`AVMovieTrack`](avmovietrack.md) — A track in a movie that conforms to the QuickTime or ISO base media file format.
- [`AVMutableComposition`](avmutablecomposition.md) — An object that you use to create a new composition from existing assets.
- [`AVMutableCompositionTrack`](avmutablecompositiontrack.md) — A mutable track in a composition that you use to insert, remove, and scale track segments without affecting their low-level representation.
- [`AVMutableMetadataItem`](avmutablemetadataitem.md) — A mutable metadata item for an audiovisual asset or for one of its tracks.
- [`AVMutableMovie`](avmutablemovie.md) — A mutable object that represents an audiovisual container that conforms to the QuickTime movie file format or a related format like MPEG-4.
- [`AVMutableMovieTrack`](avmutablemovietrack.md) — A mutable track that conforms to the QuickTime or ISO base media file format.
- [`AVURLAsset`](avurlasset.md) — An asset that represents media at a local or remote URL.

## See Also

### Property loading

- [`AVAsyncProperty`](avasyncproperty.md) — An asynchronous property that constrains its type and value.
- [`AVPartialAsyncProperty`](avpartialasyncproperty.md) — An asynchronous property that constrains its type.
- [`AVAnyAsyncProperty`](avanyasyncproperty.md) — A base class for asynchronous properties.
