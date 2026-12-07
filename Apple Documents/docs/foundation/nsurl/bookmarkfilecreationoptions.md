---
title: "NSURL.BookmarkFileCreationOptions"
path: /documentation/foundation/nsurl/bookmarkfilecreationoptions
url: https://developer.apple.com/documentation/foundation/nsurl/bookmarkfilecreationoptions
kind: typealias
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURL.BookmarkFileCreationOptions

*Type Alias*

Options used when creating file bookmark data

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
typealias BookmarkFileCreationOptions = Int
```

## Discussion

See [`NSURL.BookmarkCreationOptions`](bookmarkcreationoptions.md) for more information.

## See Also

### Working with Bookmark Data

- [`bookmarkData(withContentsOf:)`](bookmarkdata(withcontentsof_)~9b604e.md) — Initializes and returns bookmark data derived from an alias file pointed to by a specified URL.
- [`bookmarkData(options:includingResourceValuesForKeys:relativeTo:)`](bookmarkdata(options_includingresourcevaluesforkeys_relativeto_)~9760a9.md) — Returns a bookmark for the URL, created with specified options and resource values.
- [`resourceValues(forKeys:fromBookmarkData:)`](resourcevalues(forkeys_frombookmarkdata_)~605790.md) — Returns the resource values for properties identified by a specified array of keys contained in specified bookmark data.
- [`writeBookmarkData(_:to:options:)`](writebookmarkdata(__to_options_)~c8e319.md) — Creates an alias file on disk at a specified location with specified bookmark data.
- [`startAccessingSecurityScopedResource()`](startaccessingsecurityscopedresource().md) — In an app that has adopted App Sandbox, makes the resource pointed to by a security-scoped URL available to the app.
- [`stopAccessingSecurityScopedResource()`](stopaccessingsecurityscopedresource().md) — In an app that adopts App Sandbox, revokes access to the resource pointed to by a security-scoped URL.
- [`NSURL.BookmarkCreationOptions`](bookmarkcreationoptions.md) — Options used when creating bookmark data.
- [`NSURL.BookmarkResolutionOptions`](bookmarkresolutionoptions.md) — Options used when resolving bookmark data.
