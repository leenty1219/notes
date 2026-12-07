---
title: "init(data:options:)"
path: /documentation/avfoundation/avmovie/init(data:options:)
url: https://developer.apple.com/documentation/avfoundation/avmovie/init(data:options:)
kind: init
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# init(data:options:)

*Initializer*

Creates a movie object from a movie file’s data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
init(data: Data, options: [String : Any]? = nil)
```

## Parameters

- `data`: A data object that contains a movie header.
- `options`: A dictionary of options to use to initialize the movie.

## Discussion

Use this method to create movies from movie headers that aren’t stored in files, which can include movies that the pasteboard contains.

## See Also

### Creating a movie

- [`init(url:)`](init(url_)~0e5440.md) — Creates a movie that models the media at the specified URL.
- [`init(url:options:)`](init(url_options_)-1wjrq~e00a0e.md) — Creates a movie object from a movie header stored in a QuickTime movie file of ISO base media file.
- [Initialization options](../initialization-options.md) — Specify options to configure the initialization of a movie.
