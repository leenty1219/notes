---
title: "init(string:encodingInvalidCharacters:)"
path: /documentation/foundation/url/init(string:encodinginvalidcharacters:)
url: https://developer.apple.com/documentation/foundation/url/init(string:encodinginvalidcharacters:)
kind: init
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(string:encodingInvalidCharacters:)

*Initializer*

Creates a URL instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
init?(string: String, encodingInvalidCharacters: Bool)
```

## Parameters

- `string`: A URL location.
- `encodingInvalidCharacters`: A Boolean value that indicates whether the initializer attempts to encode any invalid characters in `string`.

## Discussion

If `encodingInvalidCharacters` is `true`, this initializer tries to encode the string to create a valid URL. If the URL string is still invalid after encoding, the initializer returns `nil`.

## See Also

### Creating a URL from a string

- [`init(string:)`](init(string_)~61b880.md) — Creates a URL instance from the provided string.
- [`init(string:relativeTo:)`](init(string_relativeto_)~93cfde.md) — Creates a URL instance from the provided string, relative to another URL.
- [`init(resolvingBookmarkData:options:relativeTo:bookmarkDataIsStale:)`](init(resolvingbookmarkdata_options_relativeto_bookmarkdataisstale_)-3ic6f~8c4d08.md) — Creates a URL that refers to a location specified by resolving bookmark data.
- [`init(resolvingBookmarkData:options:relativeTo:bookmarkDataIsStale:)`](init(resolvingbookmarkdata_options_relativeto_bookmarkdataisstale_)-97e6x~3fb060.md) — Initializes a URL that refers to a location specified by resolving bookmark data.
