---
title: "init(url:options:error:)"
path: /documentation/avfoundation/avmutablemovie/init(url:options:error:)-8rnnj
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/init(url:options:error:)-8rnnj
kind: init
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# init(url:options:error:)

*Initializer*

Creates a mutable movie object from a movie header stored in a QuickTime movie file of ISO base media file.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
init(url URL: URL, options: [String : Any]? = nil, error: ()) throws
```

## Parameters

- `URL`: The URL that points to a file containing a movie header.
- `options`: A dictionary that contains key for specifying the movie object initialization. Currently, no keys are defined.

## Return Value

An `AVMutableMovie` object.

## Discussion

On initialization, the [`defaultMediaDataStorage`](defaultmediadatastorage.md) property and any associated [`mediaDataStorage`](../avmutablemovietrack/mediadatastorage.md) properties are set to `nil`. To create an `AVMutableMovie` from a file and then append sample buffers to any of its tracks, you must first set one of these properties to indicate where the sample data should be written.

## See Also

### Creating a movie

- [`init(data:options:error:)`](init(data_options_error_)~951479.md) — Creates a mutable movie object from a movie stored in a data object.
- [`init(settingsFrom:options:)`](init(settingsfrom_options_)~3a30e2.md) — Creates a mutable movie object without tracks.
