---
title: "movieWithURL:options:"
path: /documentation/avfoundation/avmovie/moviewithurl:options:
url: https://developer.apple.com/documentation/avfoundation/avmovie/moviewithurl:options:
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+"
---

# movieWithURL:options:

*Type Method*

Returns a new movie object from a movie header stored in a QuickTime movie file of ISO base media file.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+

```occ
+ (instancetype) movieWithURL:(NSURL *) URL options:(NSDictionary<NSString *,id> *) options;
```

## Parameters

- `URL`: A URL that points to a file containing a movie header.
- `options`: A dictionary of initialization options with which to create the movie.

## Return Value

A movie object.

## Discussion

Upon creation, the values of the [`defaultMediaDataStorage`](defaultmediadatastorage.md) property and any associated [`mediaDataStorage`](../avmovietrack/mediadatastorage.md) properties are `nil`.

## See Also

### Creating a movie

- [`init(url:options:)`](init(url_options_)-1wjrq~e00a0e.md) — Creates a movie object from a movie header stored in a QuickTime movie file of ISO base media file.
- [`movieWithData:options:`](moviewithdata_options_~07862d.md) — Returns a new movie object from a movie file’s data.
- [`init(data:options:)`](init(data_options_)~d4c873.md) — Creates a movie object from a movie file’s data.
- [Initialization options](../initialization-options.md) — Specify options to configure the initialization of a movie.
