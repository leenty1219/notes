---
title: "makeMovieHeader(fileType:)"
path: /documentation/avfoundation/avmovie/makemovieheader(filetype:)
url: https://developer.apple.com/documentation/avfoundation/avmovie/makemovieheader(filetype:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# makeMovieHeader(fileType:)

*Instance Method*

Creates a header for a movie for the specified file type.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func makeMovieHeader(fileType: AVFileType) throws -> Data
```

## Parameters

- `fileType`: A UTI that indicates the specific file format for the movie header.

## Return Value

An [`NSData`](../../foundation/nsdata.md) object containing the movie header.

## Discussion

The created movie header is a pure reference movie, with no base URL, suitable for use on the pasteboard.

## See Also

### Creating and writing headers

- [`is(compatibleWithFileType:)`](is(compatiblewithfiletype_)~3223ee.md) — Returns a Boolean value that indicates whether the system can create a movie header of the specified type.
- [`writeHeader(to:fileType:options:)`](writeheader(to_filetype_options_)~54524c.md) — Writes the movie header to the specified URL.
- [`AVMovieWritingOptions`](../avmoviewritingoptions.md) — A structure that defines options to control the writing of a movie header to a destination URL.
