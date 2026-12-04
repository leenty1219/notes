---
title: "data"
path: /documentation/avfoundation/avmovie/data
url: https://developer.apple.com/documentation/avfoundation/avmovie/data
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# data

*Instance Property*

A data object that contains the movie file’s data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
var data: Data? { get }
```

## Discussion

The value is `nil` if you didn’t initialize the movie with data.

## See Also

### Accessing movie information

- [`url`](url.md) — A URL to a QuickTime or ISO base media file.
