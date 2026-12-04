---
title: "URL.BookmarkCreationOptions"
path: /documentation/foundation/url/bookmarkcreationoptions
url: https://developer.apple.com/documentation/foundation/url/bookmarkcreationoptions
kind: typealias
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URL.BookmarkCreationOptions

*Type Alias*

An alias for bookmark creation options.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
typealias BookmarkCreationOptions = NSURL.BookmarkCreationOptions
```

## See Also

### Creating bookmarks

- [`bookmarkData(options:includingResourceValuesForKeys:relativeTo:)`](bookmarkdata(options_includingresourcevaluesforkeys_relativeto_)~9760a9.md) — Returns bookmark data for the URL, created with specified options and resource values.
- [`bookmarkData(withContentsOf:)`](bookmarkdata(withcontentsof_)~9b604e.md) — Initializes and returns bookmark data derived from an alias file pointed to by a specified URL.
- [`writeBookmarkData(_:to:)`](writebookmarkdata(__to_)~124796.md) — Creates an alias file on disk at a specified location with specified bookmark data.
- [`resourceValues(forKeys:fromBookmarkData:)`](resourcevalues(forkeys_frombookmarkdata_)~605790.md) — Returns the resource values for properties identified by a specified array of keys contained in specified bookmark data.
- [`NSURL.BookmarkCreationOptions`](../nsurl/bookmarkcreationoptions.md) — Options used when creating bookmark data.
