---
title: "resourceValues(forKeys:fromBookmarkData:)"
path: /documentation/foundation/url/resourcevalues(forkeys:frombookmarkdata:)
url: https://developer.apple.com/documentation/foundation/url/resourcevalues(forkeys:frombookmarkdata:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# resourceValues(forKeys:fromBookmarkData:)

*Type Method*

Returns the resource values for properties identified by a specified array of keys contained in specified bookmark data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static func resourceValues(forKeys keys: Set<URLResourceKey>, fromBookmarkData data: Data) -> URLResourceValues?
```

## Discussion

If the result dictionary does not contain a resource value for one or more of the requested resource keys, it means those resource properties are not available in the bookmark data.

## See Also

### Creating bookmarks

- [`bookmarkData(options:includingResourceValuesForKeys:relativeTo:)`](bookmarkdata(options_includingresourcevaluesforkeys_relativeto_)~9760a9.md) — Returns bookmark data for the URL, created with specified options and resource values.
- [`bookmarkData(withContentsOf:)`](bookmarkdata(withcontentsof_)~9b604e.md) — Initializes and returns bookmark data derived from an alias file pointed to by a specified URL.
- [`writeBookmarkData(_:to:)`](writebookmarkdata(__to_)~124796.md) — Creates an alias file on disk at a specified location with specified bookmark data.
- [`URL.BookmarkCreationOptions`](bookmarkcreationoptions.md) — An alias for bookmark creation options.
- [`NSURL.BookmarkCreationOptions`](../nsurl/bookmarkcreationoptions.md) — Options used when creating bookmark data.
