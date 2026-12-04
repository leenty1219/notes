---
title: "movieWithData:options:"
path: /documentation/avfoundation/avmovie/moviewithdata:options:
url: https://developer.apple.com/documentation/avfoundation/avmovie/moviewithdata:options:
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# movieWithData:options:

*Type Method*

Returns a new movie object from a movie file’s data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```occ
+ (instancetype) movieWithData:(NSData *) data options:(NSDictionary<NSString *,id> *) options;
```

## Parameters

- `data`: A data object that contains a movie header.
- `options`: A dictionary of options to use to initialize the movie.

## Return Value

A movie object.

## Discussion

Use this method to create movies from movie headers that aren’t stored in files, which can include movies that the pasteboard contains.

## See Also

### Creating a movie

- [`movieWithURL:options:`](moviewithurl_options_~a86a9d.md) — Returns a new movie object from a movie header stored in a QuickTime movie file of ISO base media file.
- [`init(url:options:)`](init(url_options_)-1wjrq~e00a0e.md) — Creates a movie object from a movie header stored in a QuickTime movie file of ISO base media file.
- [`init(data:options:)`](init(data_options_)~d4c873.md) — Creates a movie object from a movie file’s data.
- [Initialization options](../initialization-options.md) — Specify options to configure the initialization of a movie.
