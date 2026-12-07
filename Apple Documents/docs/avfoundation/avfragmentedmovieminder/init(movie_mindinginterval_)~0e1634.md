---
title: "init(movie:mindingInterval:)"
path: /documentation/avfoundation/avfragmentedmovieminder/init(movie:mindinginterval:)
url: https://developer.apple.com/documentation/avfoundation/avfragmentedmovieminder/init(movie:mindinginterval:)
kind: init
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+"
---

# init(movie:mindingInterval:)

*Initializer*

Creates a movie minder and adds a movie with a minding interval.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+

```swift
init(movie: AVFragmentedMovie, mindingInterval: TimeInterval)
```

## Parameters

- `movie`: The fragmented movie object added to the movie minder.
- `mindingInterval`: The initial minding interval for the movie minder.

## Return Value

A new `AVFragmentedMovieMinder` instance.
