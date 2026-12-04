---
title: "bookmarkData(options:includingResourceValuesForKeys:relativeTo:)"
path: /documentation/foundation/url/bookmarkdata(options:includingresourcevaluesforkeys:relativeto:)
url: https://developer.apple.com/documentation/foundation/url/bookmarkdata(options:includingresourcevaluesforkeys:relativeto:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# bookmarkData(options:includingResourceValuesForKeys:relativeTo:)

*Instance Method*

Returns bookmark data for the URL, created with specified options and resource values.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func bookmarkData(options: URL.BookmarkCreationOptions = [], includingResourceValuesForKeys keys: Set<URLResourceKey>? = nil, relativeTo url: URL? = nil) throws -> Data
```

## See Also

### Creating bookmarks

- [`bookmarkData(withContentsOf:)`](bookmarkdata(withcontentsof_)~9b604e.md) — Initializes and returns bookmark data derived from an alias file pointed to by a specified URL.
- [`writeBookmarkData(_:to:)`](writebookmarkdata(__to_)~124796.md) — Creates an alias file on disk at a specified location with specified bookmark data.
- [`resourceValues(forKeys:fromBookmarkData:)`](resourcevalues(forkeys_frombookmarkdata_)~605790.md) — Returns the resource values for properties identified by a specified array of keys contained in specified bookmark data.
- [`URL.BookmarkCreationOptions`](bookmarkcreationoptions.md) — An alias for bookmark creation options.
- [`NSURL.BookmarkCreationOptions`](../nsurl/bookmarkcreationoptions.md) — Options used when creating bookmark data.
