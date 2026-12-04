---
title: "init(resolvingBookmarkData:options:relativeTo:bookmarkDataIsStale:)"
path: /documentation/foundation/url/init(resolvingbookmarkdata:options:relativeto:bookmarkdataisstale:)-97e6x
url: https://developer.apple.com/documentation/foundation/url/init(resolvingbookmarkdata:options:relativeto:bookmarkdataisstale:)-97e6x
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(resolvingBookmarkData:options:relativeTo:bookmarkDataIsStale:)

*Initializer*

Initializes a URL that refers to a location specified by resolving bookmark data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(resolvingBookmarkData data: Data, options: URL.BookmarkResolutionOptions = [], relativeTo url: URL? = nil, bookmarkDataIsStale: inout Bool) throws
```

## See Also

### Creating a URL from a string

- [`init(string:)`](init(string_)~61b880.md) — Creates a URL instance from the provided string.
- [`init(string:encodingInvalidCharacters:)`](init(string_encodinginvalidcharacters_)~f15d0d.md) — Creates a URL instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`init(string:relativeTo:)`](init(string_relativeto_)~93cfde.md) — Creates a URL instance from the provided string, relative to another URL.
- [`init(resolvingBookmarkData:options:relativeTo:bookmarkDataIsStale:)`](init(resolvingbookmarkdata_options_relativeto_bookmarkdataisstale_)-3ic6f~8c4d08.md) — Creates a URL that refers to a location specified by resolving bookmark data.
