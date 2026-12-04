---
title: "is(compatibleWithFileType:)"
path: /documentation/avfoundation/avmovie/is(compatiblewithfiletype:)
url: https://developer.apple.com/documentation/avfoundation/avmovie/is(compatiblewithfiletype:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# is(compatibleWithFileType:)

*Instance Method*

Returns a Boolean value that indicates whether the system can create a movie header of the specified type.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func `is`(compatibleWithFileType fileType: AVFileType) -> Bool
```

## Parameters

- `fileType`: A file type to test.

## Return Value

[`true`](../../swift/true.md) if the movie only contains tracks whose media types are allowed by the specified file type; otherwise, [`false`](../../swift/false.md).

## See Also

### Creating and writing headers

- [`makeMovieHeader(fileType:)`](makemovieheader(filetype_)~45c279.md) — Creates a header for a movie for the specified file type.
- [`writeHeader(to:fileType:options:)`](writeheader(to_filetype_options_)~54524c.md) — Writes the movie header to the specified URL.
- [`AVMovieWritingOptions`](../avmoviewritingoptions.md) — A structure that defines options to control the writing of a movie header to a destination URL.
