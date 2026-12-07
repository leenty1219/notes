---
title: "movieWithURL:options:error:"
path: /documentation/avfoundation/avmutablemovie/moviewithurl:options:error:
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/moviewithurl:options:error:
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# movieWithURL:options:error:

*Type Method*

Returns a new mutable movie object from a movie header stored in a QuickTime movie file of ISO base media file.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```occ
+ (instancetype) movieWithURL:(NSURL *) URL options:(NSDictionary<NSString *,id> *) options error:(NSError **) outError;
```

## Parameters

- `URL`: The URL that points to a file containing a movie header.
- `options`: A dictionary that contains key for specifying the movie object initialization. Currently, no keys are defined.
- `outError`: A description of the error that occurred. Default value is `nil`.

## Return Value

An `AVMutableMovie` object.

## Discussion

On initialization, the [`defaultMediaDataStorage`](defaultmediadatastorage.md) property and any associated [`mediaDataStorage`](../avmutablemovietrack/mediadatastorage.md) properties are set to `nil`. To create an `AVMutableMovie` from a file and then append sample buffers to any of its tracks, you must first set one of these properties to indicate where the sample data should be written.

## See Also

### Creating a movie

- [`init(url:options:error:)`](init(url_options_error_)-8rnnj~b40fad.md) — Creates a mutable movie object from a movie header stored in a QuickTime movie file of ISO base media file.
- [`movieWithData:options:error:`](moviewithdata_options_error_~b8c8c5.md) — Returns a new mutable movie object from a movie stored in a data object.
- [`init(data:options:error:)`](init(data_options_error_)~951479.md) — Creates a mutable movie object from a movie stored in a data object.
- [`movieWithSettingsFromMovie:options:error:`](moviewithsettingsfrommovie_options_error_~fda732.md) — Returns a new mutable movie object without tracks.
- [`init(settingsFrom:options:)`](init(settingsfrom_options_)~3a30e2.md) — Creates a mutable movie object without tracks.
