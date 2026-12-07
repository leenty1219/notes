---
title: "init(url:)"
path: /documentation/avfoundation/avmovie/init(url:)
url: https://developer.apple.com/documentation/avfoundation/avmovie/init(url:)
kind: init
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+"
---

# init(url:)

*Initializer*

Creates a movie that models the media at the specified URL.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+

```swift
convenience init(url: URL)
```

## Parameters

- `url`: A URL to a local, remote, or HTTP Live Streaming media resource.

## See Also

### Creating a movie

- [`init(url:options:)`](init(url_options_)-1wjrq~e00a0e.md) — Creates a movie object from a movie header stored in a QuickTime movie file of ISO base media file.
- [`init(data:options:)`](init(data_options_)~d4c873.md) — Creates a movie object from a movie file’s data.
- [Initialization options](../initialization-options.md) — Specify options to configure the initialization of a movie.
