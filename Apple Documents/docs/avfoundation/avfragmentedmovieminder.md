---
title: "AVFragmentedMovieMinder"
path: /documentation/avfoundation/avfragmentedmovieminder
url: https://developer.apple.com/documentation/avfoundation/avfragmentedmovieminder
kind: class
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+"
---

# AVFragmentedMovieMinder

*Class*

An object that checks whether a fragmented movie appends additional movie fragments.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+

```swift
class AVFragmentedMovieMinder
```

## Overview

This class is identical to [`AVFragmentedAssetMinder`](avfragmentedassetminder.md) except that it’s capable of minding only assets of type [`AVFragmentedMovie`](avfragmentedmovie.md).

## Topics

### Creating a movie minder

- [`init(movie:mindingInterval:)`](avfragmentedmovieminder/init(movie_mindinginterval_)~0e1634.md) — Creates a movie minder and adds a movie with a minding interval.

### Adding and removing movies

- [`movies`](avfragmentedmovieminder/movies.md) — An array containing the fragmented movie objects being minded.
- [`add(_:)`](avfragmentedmovieminder/add(__)~29d7c7.md) — Adds a fragmented movie to the array of movies being minded.
- [`remove(_:)`](avfragmentedmovieminder/remove(__)~429b14.md) — Removes a fragmented movie from the array of movies being minded.

### Accessing minder information

- [`mindingInterval`](avfragmentedmovieminder/mindinginterval.md) — The amount of time between checks for additional movie fragments.

## Relationships

### Inherits From

- [`AVFragmentedAssetMinder`](avfragmentedassetminder.md) — An object that periodically checks whether the system adds new fragments to a fragmented asset.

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

### Fragmented movies

- [`AVFragmentedMovie`](avfragmentedmovie.md) — An object that represents a fragmented movie file.
- [`AVFragmentedMovieTrack`](avfragmentedmovietrack.md) — An object that represents a track in a fragmented movie.
- [`AVFragmentMinding`](avfragmentminding.md) — A protocol that defines whether an asset supports fragment minding.
