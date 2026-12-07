---
title: "writeHeader(to:fileType:options:)"
path: /documentation/avfoundation/avmovie/writeheader(to:filetype:options:)
url: https://developer.apple.com/documentation/avfoundation/avmovie/writeheader(to:filetype:options:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# writeHeader(to:fileType:options:)

*Instance Method*

Writes the movie header to the specified URL.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func writeHeader(to URL: URL, fileType: AVFileType, options: AVMovieWritingOptions = []) throws
```

## Parameters

- `URL`: The URL indicating where to write the movie header.
- `fileType`: A UTI that indicates the specific file format for the movie header.
- `options`: The [`AVMovieWritingOptions`](../avmoviewritingoptions.md) constants whose bits specify the options for writing the movie header.

## See Also

### Creating and writing headers

- [`is(compatibleWithFileType:)`](is(compatiblewithfiletype_)~3223ee.md) — Returns a Boolean value that indicates whether the system can create a movie header of the specified type.
- [`makeMovieHeader(fileType:)`](makemovieheader(filetype_)~45c279.md) — Creates a header for a movie for the specified file type.
- [`AVMovieWritingOptions`](../avmoviewritingoptions.md) — A structure that defines options to control the writing of a movie header to a destination URL.
