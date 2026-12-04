---
title: "truncateDestinationToMovieHeaderOnly"
path: /documentation/avfoundation/avmoviewritingoptions/truncatedestinationtomovieheaderonly
url: https://developer.apple.com/documentation/avfoundation/avmoviewritingoptions/truncatedestinationtomovieheaderonly
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# truncateDestinationToMovieHeaderOnly

*Type Property*

The movie header overwrites all existing data and creates a pure reference movie file.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
static var truncateDestinationToMovieHeaderOnly: AVMovieWritingOptions { get }
```

## Discussion

Creates a file type box at the beginning of the destination file.

## See Also

### Writing options

- [`addMovieHeaderToDestination`](addmovieheadertodestination.md) — The new movie header overwrites any existing movie header.
