---
title: "AVMovie"
path: /documentation/avfoundation/avmovie
url: https://developer.apple.com/documentation/avfoundation/avmovie
kind: class
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+"
---

# AVMovie

*Class*

An object that represents an audiovisual container that conforms to the QuickTime movie file format or a related format like MPEG-4.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+

```swift
class AVMovie
```

## Overview

`AVMovie` supports operations involving the format-specific portions of the QuickTime movie model that [`AVAsset`](avasset.md) doesn’t support. For instance, retrieving the movie header from an existing QuickTime movie file. You can also use `AVMovie` to write a movie header into a new file, thereby creating a reference movie.

## Topics

### Creating a movie

- [`init(url:)`](avmovie/init(url_)~0e5440.md) — Creates a movie that models the media at the specified URL.
- [`init(url:options:)`](avmovie/init(url_options_)-1wjrq~e00a0e.md) — Creates a movie object from a movie header stored in a QuickTime movie file of ISO base media file.
- [`init(data:options:)`](avmovie/init(data_options_)~d4c873.md) — Creates a movie object from a movie file’s data.
- [Initialization options](initialization-options.md) — Specify options to configure the initialization of a movie.

### Determining supported file types

- [`movieTypes()`](avmovie/movietypes().md) — Returns the file types that a movie supports.

### Loading tracks

- [`tracks`](avpartialasyncproperty/tracks-80a83.md) — The tracks that a movie contains.
- [`loadTrack(withTrackID:completionHandler:)`](avmovie/loadtrack(withtrackid_completionhandler_)~23e90d.md) — Loads a track that contains the specified identifier.
- [`loadTracks(withMediaType:completionHandler:)`](avmovie/loadtracks(withmediatype_completionhandler_)~81905a.md) — Loads tracks that contain media of a specified type.
- [`loadTracks(withMediaCharacteristic:completionHandler:)`](avmovie/loadtracks(withmediacharacteristic_completionhandler_)~507fa0.md) — Loads tracks that contain media of a specified characteristic.

### Creating and writing headers

- [`is(compatibleWithFileType:)`](avmovie/is(compatiblewithfiletype_)~3223ee.md) — Returns a Boolean value that indicates whether the system can create a movie header of the specified type.
- [`makeMovieHeader(fileType:)`](avmovie/makemovieheader(filetype_)~45c279.md) — Creates a header for a movie for the specified file type.
- [`writeHeader(to:fileType:options:)`](avmovie/writeheader(to_filetype_options_)~54524c.md) — Writes the movie header to the specified URL.
- [`AVMovieWritingOptions`](avmoviewritingoptions.md) — A structure that defines options to control the writing of a movie header to a destination URL.

### Determining fragment support

- [`canContainMovieFragments`](avmovie/cancontainmoviefragments.md) — A Boolean value that indicates whether fragments can extend the movie file.
- [`containsMovieFragments`](avmovie/containsmoviefragments.md) — A Boolean value that indicates whether at least one movie fragment extends the movie file.

### Accessing movie information

- [`url`](avmovie/url.md) — A URL to a QuickTime or ISO base media file.
- [`data`](avmovie/data.md) — A data object that contains the movie file’s data.

### Accessing tracks

- [`tracks`](avmovie/tracks.md) — The tracks that a movie contains.
- [`track(withTrackID:)`](avmovie/track(withtrackid_)~8a9e8c.md) — Retrieves a track in the movie that contains the specified identifier. *(deprecated)*
- [`tracks(withMediaType:)`](avmovie/tracks(withmediatype_)~338d90.md) — Retrieves tracks in the movie that present media of the specified type. *(deprecated)*
- [`tracks(withMediaCharacteristic:)`](avmovie/tracks(withmediacharacteristic_)~604357.md) — Retrieves tracks in the movie that present media of the specified characteristic. *(deprecated)*

### Accessing data storage

- [`defaultMediaDataStorage`](avmovie/defaultmediadatastorage.md) — The default storage container for media data added to a movie.

### Initializers

- [`init(URL:options:)`](avmovie/init(url_options_)-3tgg4~191efe.md)
- [`init(URL:options:)`](avmovie/init(url_options_)-9sf6c~3f3924.md)

## Relationships

### Inherits From

- [`AVAsset`](avasset.md) — An object that models timed audiovisual media.

### Inherited By

- [`AVFragmentedMovie`](avfragmentedmovie.md) — An object that represents a fragmented movie file.
- [`AVMutableMovie`](avmutablemovie.md) — A mutable object that represents an audiovisual container that conforms to the QuickTime movie file format or a related format like MPEG-4.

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

### Movies

- [`AVMovieTrack`](avmovietrack.md) — A track in a movie that conforms to the QuickTime or ISO base media file format.
