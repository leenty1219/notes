---
title: "init(data:options:error:)"
path: /documentation/avfoundation/avmutablemovie/init(data:options:error:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/init(data:options:error:)
kind: init
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# init(data:options:error:)

*Initializer*

Creates a mutable movie object from a movie stored in a data object.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
init(data: Data, options: [String : Any]? = nil, error: ()) throws
```

## Parameters

- `data`: An `NSData` object that contains a movie header.
- `options`: A dictionary that contains key for specifying the movie object initialization. Currently, no keys are defined.

## Return Value

An `AVMutableMovie` object.

## Discussion

On initialization, the [`defaultMediaDataStorage`](defaultmediadatastorage.md) property and any associated [`mediaDataStorage`](../avmutablemovietrack/mediadatastorage.md) properties are set to `nil`. To create an `AVMutableMovie` from a file and then append sample buffers to any of its tracks, you must first set one of these properties to indicate where the sample data should be written.

Use this method to create movies from movie headers that are not stored in files, which can include movies on the pasteboard.

## See Also

### Creating a movie

- [`init(url:options:error:)`](init(url_options_error_)-8rnnj~b40fad.md) — Creates a mutable movie object from a movie header stored in a QuickTime movie file of ISO base media file.
- [`init(settingsFrom:options:)`](init(settingsfrom_options_)~3a30e2.md) — Creates a mutable movie object without tracks.
