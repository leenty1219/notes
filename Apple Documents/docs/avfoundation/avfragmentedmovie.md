---
title: "AVFragmentedMovie"
path: /documentation/avfoundation/avfragmentedmovie
url: https://developer.apple.com/documentation/avfoundation/avfragmentedmovie
kind: class
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+"
---

# AVFragmentedMovie

*Class*

An object that represents a fragmented movie file.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+

```swift
class AVFragmentedMovie
```

## Topics

### Loading tracks

- [`tracks`](avpartialasyncproperty/tracks-7fr6q.md) — The tracks that a movie contains.
- [`loadTrack(withTrackID:completionHandler:)`](avfragmentedmovie/loadtrack(withtrackid_completionhandler_)~23e90d.md) — Loads a track that contains the specified identifier.
- [`loadTracks(withMediaType:completionHandler:)`](avfragmentedmovie/loadtracks(withmediatype_completionhandler_)~81905a.md) — Loads tracks that contain media of a specified type.
- [`loadTracks(withMediaCharacteristic:completionHandler:)`](avfragmentedmovie/loadtracks(withmediacharacteristic_completionhandler_)~507fa0.md) — Loads tracks that contain media of a specified characteristic.

### Accessing tracks

- [`tracks`](avfragmentedmovie/tracks.md) — The tracks that a movie contains.
- [`track(withTrackID:)`](avfragmentedmovie/track(withtrackid_)~8a9e8c.md) — Retrieves a track in the movie that contains the specified identifier. *(deprecated)*
- [`tracks(withMediaType:)`](avfragmentedmovie/tracks(withmediatype_)~338d90.md) — Retrieves tracks in the movie that present media of the specified type. *(deprecated)*
- [`tracks(withMediaCharacteristic:)`](avfragmentedmovie/tracks(withmediacharacteristic_)~604357.md) — Retrieves tracks in the movie that present media of the specified characteristic. *(deprecated)*

## Relationships

### Inherits From

- [`AVMovie`](avmovie.md) — An object that represents an audiovisual container that conforms to the QuickTime movie file format or a related format like MPEG-4.

### Conforms To

- [`AVAsynchronousKeyValueLoading`](avasynchronouskeyvalueloading.md) — A protocol that defines the interface to load media data asynchronously.
- [`AVFragmentMinding`](avfragmentminding.md) — A protocol that defines whether an asset supports fragment minding.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](../foundation/nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Fragmented movies

- [`AVFragmentedMovieTrack`](avfragmentedmovietrack.md) — An object that represents a track in a fragmented movie.
- [`AVFragmentedMovieMinder`](avfragmentedmovieminder.md) — An object that checks whether a fragmented movie appends additional movie fragments.
- [`AVFragmentMinding`](avfragmentminding.md) — A protocol that defines whether an asset supports fragment minding.
