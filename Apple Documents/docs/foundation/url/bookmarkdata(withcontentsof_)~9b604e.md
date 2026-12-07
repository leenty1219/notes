---
title: "bookmarkData(withContentsOf:)"
path: /documentation/foundation/url/bookmarkdata(withcontentsof:)
url: https://developer.apple.com/documentation/foundation/url/bookmarkdata(withcontentsof:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# bookmarkData(withContentsOf:)

*Type Method*

Initializes and returns bookmark data derived from an alias file pointed to by a specified URL.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static func bookmarkData(withContentsOf url: URL) throws -> Data
```

## Discussion

If bookmarkFileURL refers to an alias file created prior to OS X 10.6 that contains Alias Manager information but no bookmark data, this method synthesizes bookmark data for the file.

## See Also

### Creating bookmarks

- [`bookmarkData(options:includingResourceValuesForKeys:relativeTo:)`](bookmarkdata(options_includingresourcevaluesforkeys_relativeto_)~9760a9.md) — Returns bookmark data for the URL, created with specified options and resource values.
- [`writeBookmarkData(_:to:)`](writebookmarkdata(__to_)~124796.md) — Creates an alias file on disk at a specified location with specified bookmark data.
- [`resourceValues(forKeys:fromBookmarkData:)`](resourcevalues(forkeys_frombookmarkdata_)~605790.md) — Returns the resource values for properties identified by a specified array of keys contained in specified bookmark data.
- [`URL.BookmarkCreationOptions`](bookmarkcreationoptions.md) — An alias for bookmark creation options.
- [`NSURL.BookmarkCreationOptions`](../nsurl/bookmarkcreationoptions.md) — Options used when creating bookmark data.
