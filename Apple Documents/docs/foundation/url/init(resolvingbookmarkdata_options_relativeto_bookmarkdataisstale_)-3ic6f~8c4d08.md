---
title: "init(resolvingBookmarkData:options:relativeTo:bookmarkDataIsStale:)"
path: /documentation/foundation/url/init(resolvingbookmarkdata:options:relativeto:bookmarkdataisstale:)-3ic6f
url: https://developer.apple.com/documentation/foundation/url/init(resolvingbookmarkdata:options:relativeto:bookmarkdataisstale:)-3ic6f
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+, Swift 4.2+"
---

# init(resolvingBookmarkData:options:relativeTo:bookmarkDataIsStale:)

*Initializer*

Creates a URL that refers to a location specified by resolving bookmark data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+, Swift 4.2+

```swift
init(resolvingBookmarkData data: Data, options: URL.BookmarkResolutionOptions = [], relativeTo url: URL? = nil, bookmarkDataIsStale: inout Bool) throws
```

## Parameters

- `data`: The bookmark data used to construct a URL.
- `options`: Options taken into account when resolving the bookmark data.

  To resolve a security-scoped bookmark to support App Sandbox, include the [`withSecurityScope`](../nsurl/bookmarkresolutionoptions/withsecurityscope.md) option.
- `url`: The base URL that the bookmark data is relative to.

  If you’re resolving a security-scoped bookmark to obtain a security-scoped URL, use this parameter as follows:

  - To resolve an app-scoped bookmark, use a value of `nil`.
- To resolve a document-scoped bookmark, use the *absolute* path (despite this parameter’s name) to the document from which you retrieved the bookmark.

  App Sandbox doesn’t restrict which URL values you can pass to this parameter.
- `bookmarkDataIsStale`: On return, if `true`, the bookmark data is stale. Your app should create a new bookmark using the returned URL and use it in place of any stored copies of the existing bookmark.

## See Also

### Creating a URL from a string

- [`init(string:)`](init(string_)~61b880.md) — Creates a URL instance from the provided string.
- [`init(string:encodingInvalidCharacters:)`](init(string_encodinginvalidcharacters_)~f15d0d.md) — Creates a URL instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`init(string:relativeTo:)`](init(string_relativeto_)~93cfde.md) — Creates a URL instance from the provided string, relative to another URL.
- [`init(resolvingBookmarkData:options:relativeTo:bookmarkDataIsStale:)`](init(resolvingbookmarkdata_options_relativeto_bookmarkdataisstale_)-97e6x~3fb060.md) — Initializes a URL that refers to a location specified by resolving bookmark data.
