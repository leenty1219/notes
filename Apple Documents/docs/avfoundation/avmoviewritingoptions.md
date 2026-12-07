---
title: "AVMovieWritingOptions"
path: /documentation/avfoundation/avmoviewritingoptions
url: https://developer.apple.com/documentation/avfoundation/avmoviewritingoptions
kind: struct
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# AVMovieWritingOptions

*Structure*

A structure that defines options to control the writing of a movie header to a destination URL.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
struct AVMovieWritingOptions
```

## Topics

### Writing options

- [`addMovieHeaderToDestination`](avmoviewritingoptions/addmovieheadertodestination.md) — The new movie header overwrites any existing movie header.
- [`truncateDestinationToMovieHeaderOnly`](avmoviewritingoptions/truncatedestinationtomovieheaderonly.md) — The movie header overwrites all existing data and creates a pure reference movie file.

### Initializers

- [`init(rawValue:)`](avmoviewritingoptions/init(rawvalue_)~856649.md) — Creates a movie writing options structure.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Creating and writing headers

- [`is(compatibleWithFileType:)`](avmovie/is(compatiblewithfiletype_)~3223ee.md) — Returns a Boolean value that indicates whether the system can create a movie header of the specified type.
- [`makeMovieHeader(fileType:)`](avmovie/makemovieheader(filetype_)~45c279.md) — Creates a header for a movie for the specified file type.
- [`writeHeader(to:fileType:options:)`](avmovie/writeheader(to_filetype_options_)~54524c.md) — Writes the movie header to the specified URL.
