---
title: "canContainMovieFragments"
path: /documentation/avfoundation/avmovie/cancontainmoviefragments
url: https://developer.apple.com/documentation/avfoundation/avmovie/cancontainmoviefragments
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+"
---

# canContainMovieFragments

*Instance Property*

A Boolean value that indicates whether fragments can extend the movie file.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+

```swift
var canContainMovieFragments: Bool { get }
```

## Discussion

The value of this property is `YES` if an `mvex` box is present in the `moov` box. The `mvex` box is necessary to signal the possible presence of later `moof` boxes.

## See Also

### Determining fragment support

- [`containsMovieFragments`](containsmoviefragments.md) — A Boolean value that indicates whether at least one movie fragment extends the movie file.
