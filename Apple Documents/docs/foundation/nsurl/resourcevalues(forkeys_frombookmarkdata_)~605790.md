---
title: "resourceValues(forKeys:fromBookmarkData:)"
path: /documentation/foundation/nsurl/resourcevalues(forkeys:frombookmarkdata:)
url: https://developer.apple.com/documentation/foundation/nsurl/resourcevalues(forkeys:frombookmarkdata:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# resourceValues(forKeys:fromBookmarkData:)

*Type Method*

Returns the resource values for properties identified by a specified array of keys contained in specified bookmark data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func resourceValues(forKeys keys: [URLResourceKey], fromBookmarkData bookmarkData: Data) -> [URLResourceKey : Any]?
```

## Parameters

- `keys`: An array of names of URL resource properties. In addition to the standard, system-defined resource properties, you can also request any custom properties that you provided when you created the bookmark. See the [`bookmarkData(options:includingResourceValuesForKeys:relativeTo:)`](bookmarkdata(options_includingresourcevaluesforkeys_relativeto_)~9760a9.md) method for details.
- `bookmarkData`: The bookmark data from which you want to retrieve resource values.

## Return Value

A dictionary of the requested resource values contained in `bookmarkData`.

## See Also

### Related Documentation

- [`URLResourceKey`](../urlresourcekey.md) — Keys that apply to file system URLs.

### Working with Bookmark Data

- [`bookmarkData(withContentsOf:)`](bookmarkdata(withcontentsof_)~9b604e.md) — Initializes and returns bookmark data derived from an alias file pointed to by a specified URL.
- [`bookmarkData(options:includingResourceValuesForKeys:relativeTo:)`](bookmarkdata(options_includingresourcevaluesforkeys_relativeto_)~9760a9.md) — Returns a bookmark for the URL, created with specified options and resource values.
- [`writeBookmarkData(_:to:options:)`](writebookmarkdata(__to_options_)~c8e319.md) — Creates an alias file on disk at a specified location with specified bookmark data.
- [`startAccessingSecurityScopedResource()`](startaccessingsecurityscopedresource().md) — In an app that has adopted App Sandbox, makes the resource pointed to by a security-scoped URL available to the app.
- [`stopAccessingSecurityScopedResource()`](stopaccessingsecurityscopedresource().md) — In an app that adopts App Sandbox, revokes access to the resource pointed to by a security-scoped URL.
- [`NSURL.BookmarkFileCreationOptions`](bookmarkfilecreationoptions.md) — Options used when creating file bookmark data
- [`NSURL.BookmarkCreationOptions`](bookmarkcreationoptions.md) — Options used when creating bookmark data.
- [`NSURL.BookmarkResolutionOptions`](bookmarkresolutionoptions.md) — Options used when resolving bookmark data.
