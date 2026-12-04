---
title: "containsMovieFragments"
path: /documentation/avfoundation/avmovie/containsmoviefragments
url: https://developer.apple.com/documentation/avfoundation/avmovie/containsmoviefragments
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# containsMovieFragments

*Instance Property*

A Boolean value that indicates whether at least one movie fragment extends the movie file.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
var containsMovieFragments: Bool { get }
```

## Discussion

This property is `YES` if [`canContainMovieFragments`](cancontainmoviefragments.md) is `YES` and at least one `moof` box is present after the `moov` box.

## See Also

### Determining fragment support

- [`canContainMovieFragments`](cancontainmoviefragments.md) — A Boolean value that indicates whether fragments can extend the movie file.
