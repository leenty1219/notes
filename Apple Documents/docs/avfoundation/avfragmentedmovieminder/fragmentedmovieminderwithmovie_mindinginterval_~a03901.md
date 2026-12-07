---
title: "fragmentedMovieMinderWithMovie:mindingInterval:"
path: /documentation/avfoundation/avfragmentedmovieminder/fragmentedmovieminderwithmovie:mindinginterval:
url: https://developer.apple.com/documentation/avfoundation/avfragmentedmovieminder/fragmentedmovieminderwithmovie:mindinginterval:
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+"
---

# fragmentedMovieMinderWithMovie:mindingInterval:

*Type Method*

Creates a movie minder and adds a movie with a minding interval.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+

```occ
+ (instancetype) fragmentedMovieMinderWithMovie:(AVFragmentedMovie *) movie mindingInterval:(NSTimeInterval) mindingInterval;
```

## Parameters

- `movie`: The fragmented movie object added to the movie minder.
- `mindingInterval`: The initial minding interval for the movie minder.

## Return Value

A new `AVFragmentedMovieMinder` instance.

## See Also

### Creating a movie minder

- [`init(movie:mindingInterval:)`](init(movie_mindinginterval_)~0e1634.md) — Creates a movie minder and adds a movie with a minding interval.
