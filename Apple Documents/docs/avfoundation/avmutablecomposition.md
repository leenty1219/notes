---
title: "AVMutableComposition"
path: /documentation/avfoundation/avmutablecomposition
url: https://developer.apple.com/documentation/avfoundation/avmutablecomposition
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVMutableComposition

*Class*

An object that you use to create a new composition from existing assets.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVMutableComposition
```

## Overview

Use this object to add and remove composition tracks, and add, remove, and scale their time ranges. You can make an immutable snapshot of a mutable composition for playback and inspection as follows:

```swift
// Use a mutable composition object you create.
let mutableComposition = AVMutableComposition()
        
guard let composition = mutableComposition.copy() as? AVComposition else { return }
        
// Create a player item to inspect and play the composition.
let playerItem = AVPlayerItem(asset: composition)
```

## Topics

### Creating a composition

- [`init(urlAssetInitializationOptions:)`](avmutablecomposition/init(urlassetinitializationoptions_)-rh4y~81d79b.md) — Creates a mutable composition that uses the specified initialization options.

### Loading tracks

- [`tracks`](avpartialasyncproperty/tracks-92p4a.md) — The tracks that a composition contains.
- [`loadTrack(withTrackID:completionHandler:)`](avmutablecomposition/loadtrack(withtrackid_completionhandler_)~23e90d.md) — Loads a track that contains the specified identifier.
- [`loadTracks(withMediaType:completionHandler:)`](avmutablecomposition/loadtracks(withmediatype_completionhandler_)~81905a.md) — Loads tracks that contain media of a specified type.
- [`loadTracks(withMediaCharacteristic:completionHandler:)`](avmutablecomposition/loadtracks(withmediacharacteristic_completionhandler_)~507fa0.md) — Loads tracks that contain media of a specified characteristic.

### Accessing tracks

- [`tracks`](avmutablecomposition/tracks.md) — The tracks that a composition contains.
- [`track(withTrackID:)`](avmutablecomposition/track(withtrackid_)~8a9e8c.md) — Returns a track that contains the specified identifier.
- [`tracks(withMediaType:)`](avmutablecomposition/tracks(withmediatype_)~338d90.md) — Returns tracks that contain media of a specified type.
- [`tracks(withMediaCharacteristic:)`](avmutablecomposition/tracks(withmediacharacteristic_)~604357.md) — Returns tracks that contain media of a specified characteristic.

### Managing composition tracks

- [`mutableTrack(compatibleWith:)`](avmutablecomposition/mutabletrack(compatiblewith_)~0750f8.md) — Returns a composition track into which you can insert any time range of the specified asset track.
- [`addMutableTrack(withMediaType:preferredTrackID:)`](avmutablecomposition/addmutabletrack(withmediatype_preferredtrackid_)~7a20d4.md) — Adds an empty track to a composition.
- [`removeTrack(_:)`](avmutablecomposition/removetrack(__)~a718e4.md) — Removes a specified track from the composition.

### Managing Cinematic tracks

- [`addTracks(for:preferredStartingTrackID:)`](avmutablecomposition/addtracks(for_preferredstartingtrackid_)~8a67ee.md)

### Managing time ranges

- [`removeTimeRange(_:)`](avmutablecomposition/removetimerange(__)~99e34c.md) — Removes a specified time range from all tracks of the composition.
- [`scaleTimeRange(_:toDuration:)`](avmutablecomposition/scaletimerange(__toduration_)~662e32.md) — Changes the duration of all tracks in a given time range.
- [`insertEmptyTimeRange(_:)`](avmutablecomposition/insertemptytimerange(__)~337067.md) — Adds or extends an empty time range within all tracks of the composition.
- [`insertTimeRange(_:of:at:completionHandler:)`](avmutablecomposition/inserttimerange(__of_at_completionhandler_)~74eabe.md) — Inserts all tracks of an asset for a time range into a composition. *(deprecated)*
- [`insertTimeRange(_:of:at:)`](avmutablecomposition/inserttimerange(__of_at_)~73f6ab.md) — Inserts all the tracks within a given time range of a specified asset into the composition. *(deprecated)*

### Configuring video size

- [`naturalSize`](avmutablecomposition/naturalsize.md) — The encoded or authored size of the visual portion of the asset.

### Instance methods

- [`insertTimeRange(_:of:at:isolation:)`](avmutablecomposition/inserttimerange(__of_at_isolation_)~bdfba8.md)

### Initializers

- [`init(URLAssetInitializationOptions:)`](avmutablecomposition/init(urlassetinitializationoptions_)-6codz~8450f1.md)

## Relationships

### Inherits From

- [`AVComposition`](avcomposition.md) — An object that combines and arranges media from multiple assets into a single composite asset that you can play or process.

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

### Mutable compositions

- [`AVMutableCompositionTrack`](avmutablecompositiontrack.md) — A mutable track in a composition that you use to insert, remove, and scale track segments without affecting their low-level representation.
