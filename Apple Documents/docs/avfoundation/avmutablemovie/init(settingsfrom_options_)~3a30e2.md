---
title: "init(settingsFrom:options:)"
path: /documentation/avfoundation/avmutablemovie/init(settingsfrom:options:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/init(settingsfrom:options:)
kind: init
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# init(settingsFrom:options:)

*Initializer*

Creates a mutable movie object without tracks.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
init(settingsFrom movie: AVMovie?, options: [String : Any]? = nil) throws
```

## Parameters

- `movie`: A movie object that contains settings from an existing movie.
- `options`: A dictionary that contains key for specifying the movie object initialization. Currently, no keys are defined.

## Return Value

An `AVMutableMovie` object.

## Discussion

On initialization, the [`defaultMediaDataStorage`](defaultmediadatastorage.md) property and any associated [`mediaDataStorage`](../avmutablemovietrack/mediadatastorage.md) properties are set to `nil`. To create an `AVMutableMovie` from a file and then append sample buffers to any of its tracks, you must first set one of these properties to indicate where the sample data should be written.

## See Also

### Creating a movie

- [`init(url:options:error:)`](init(url_options_error_)-8rnnj~b40fad.md) — Creates a mutable movie object from a movie header stored in a QuickTime movie file of ISO base media file.
- [`init(data:options:error:)`](init(data_options_error_)~951479.md) — Creates a mutable movie object from a movie stored in a data object.
