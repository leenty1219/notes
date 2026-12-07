---
title: "stopAccessingSecurityScopedResource()"
path: /documentation/foundation/nsurl/stopaccessingsecurityscopedresource()
url: https://developer.apple.com/documentation/foundation/nsurl/stopaccessingsecurityscopedresource()
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# stopAccessingSecurityScopedResource()

*Instance Method*

In an app that adopts App Sandbox, revokes access to the resource pointed to by a security-scoped URL.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func stopAccessingSecurityScopedResource()
```

## Discussion

When you no longer need access to a file or directory pointed to by a security-scoped URL, such as one returned by resolving a security-scoped bookmark, call this method on the URL to relinquish access. You can also use its Core Foundation equivalent, the [`CFURLStopAccessingSecurityScopedResource(_:)`](../../corefoundation/cfurlstopaccessingsecurityscopedresource(__)~dc130d.md) function.

You must balance each call to [`startAccessingSecurityScopedResource()`](startaccessingsecurityscopedresource().md) for a given security-scoped URL with a call to [`stopAccessingSecurityScopedResource()`](stopaccessingsecurityscopedresource().md). When you make the last balanced call to [`stopAccessingSecurityScopedResource()`](stopaccessingsecurityscopedresource().md), you immediately lose access to the resource in question.

> **Warning**
>
>  If you fail to relinquish your access to file-system resources when you no longer need them, your app leaks kernel resources. If sufficient kernel resources leak, your app loses its ability to add file-system locations to its sandbox, such as with Powerbox or security-scoped bookmarks, until relaunched.

If you call this method on a URL whose referenced resource you don’t have access to, nothing happens.

> **Version note**
>
>  Security-scoped bookmarks aren’t available in versions of macOS prior to OS X 10.7.3.

## See Also

### Working with Bookmark Data

- [`bookmarkData(withContentsOf:)`](bookmarkdata(withcontentsof_)~9b604e.md) — Initializes and returns bookmark data derived from an alias file pointed to by a specified URL.
- [`bookmarkData(options:includingResourceValuesForKeys:relativeTo:)`](bookmarkdata(options_includingresourcevaluesforkeys_relativeto_)~9760a9.md) — Returns a bookmark for the URL, created with specified options and resource values.
- [`resourceValues(forKeys:fromBookmarkData:)`](resourcevalues(forkeys_frombookmarkdata_)~605790.md) — Returns the resource values for properties identified by a specified array of keys contained in specified bookmark data.
- [`writeBookmarkData(_:to:options:)`](writebookmarkdata(__to_options_)~c8e319.md) — Creates an alias file on disk at a specified location with specified bookmark data.
- [`startAccessingSecurityScopedResource()`](startaccessingsecurityscopedresource().md) — In an app that has adopted App Sandbox, makes the resource pointed to by a security-scoped URL available to the app.
- [`NSURL.BookmarkFileCreationOptions`](bookmarkfilecreationoptions.md) — Options used when creating file bookmark data
- [`NSURL.BookmarkCreationOptions`](bookmarkcreationoptions.md) — Options used when creating bookmark data.
- [`NSURL.BookmarkResolutionOptions`](bookmarkresolutionoptions.md) — Options used when resolving bookmark data.
