---
title: "init(url:options:)"
path: /documentation/avfoundation/avmovie/init(url:options:)-1wjrq
url: https://developer.apple.com/documentation/avfoundation/avmovie/init(url:options:)-1wjrq
kind: init
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+"
---

# init(url:options:)

*Initializer*

Creates a movie object from a movie header stored in a QuickTime movie file of ISO base media file.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+

```swift
init(url URL: URL, options: [String : Any]? = nil)
```

## Parameters

- `URL`: A URL that points to a file containing a movie header.
- `options`: A dictionary of options to use to initialize the movie.

## Discussion

Upon creation, the values of the [`defaultMediaDataStorage`](defaultmediadatastorage.md) property and any associated [`mediaDataStorage`](../avmovietrack/mediadatastorage.md) properties are `nil`.

## See Also

### Creating a movie

- [`init(url:)`](init(url_)~0e5440.md) — Creates a movie that models the media at the specified URL.
- [`init(data:options:)`](init(data_options_)~d4c873.md) — Creates a movie object from a movie file’s data.
- [Initialization options](../initialization-options.md) — Specify options to configure the initialization of a movie.
