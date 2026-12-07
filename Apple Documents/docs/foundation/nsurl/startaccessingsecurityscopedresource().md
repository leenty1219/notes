---
title: "startAccessingSecurityScopedResource()"
path: /documentation/foundation/nsurl/startaccessingsecurityscopedresource()
url: https://developer.apple.com/documentation/foundation/nsurl/startaccessingsecurityscopedresource()
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# startAccessingSecurityScopedResource()

*Instance Method*

In an app that has adopted App Sandbox, makes the resource pointed to by a security-scoped URL available to the app.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func startAccessingSecurityScopedResource() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the request to access the resource succeeded; otherwise, [`false`](../../swift/false.md).

## Discussion

When you obtain a security-scoped URL, such as by resolving a security-scoped bookmark, you can’t immediately use the resource it points to. To make the resource available to your app, by way of adding its location to your app’s sandbox, call this method on the security-scoped URL. You can also use Core Foundation equivalent, the [`CFURLStartAccessingSecurityScopedResource(_:)`](../../corefoundation/cfurlstartaccessingsecurityscopedresource(__)~b08613.md) function.

If this method returns [`true`](../../swift/true.md), then you must relinquish access as soon as you finish using the resource. Call the [`stopAccessingSecurityScopedResource()`](stopaccessingsecurityscopedresource().md) method to relinquish access. You must balance each call to [`startAccessingSecurityScopedResource()`](startaccessingsecurityscopedresource().md) for a given security-scoped URL with a call to [`stopAccessingSecurityScopedResource()`](stopaccessingsecurityscopedresource().md). When you make the last balanced call to [`stopAccessingSecurityScopedResource()`](stopaccessingsecurityscopedresource().md), you immediately lose access to the resource in question.

> **Warning**
>
>  If you fail to relinquish your access to file-system resources when you no longer need them, your app leaks kernel resources. If sufficient kernel resources leak, your app loses its ability to add file-system locations to its sandbox, such as with Powerbox or security-scoped bookmarks, until relaunched.

> **Version note**
>
>  Security-scoped bookmarks aren’t available in versions of macOS prior to OS X 10.7.3.

## See Also

### Working with Bookmark Data

- [`bookmarkData(withContentsOf:)`](bookmarkdata(withcontentsof_)~9b604e.md) — Initializes and returns bookmark data derived from an alias file pointed to by a specified URL.
- [`bookmarkData(options:includingResourceValuesForKeys:relativeTo:)`](bookmarkdata(options_includingresourcevaluesforkeys_relativeto_)~9760a9.md) — Returns a bookmark for the URL, created with specified options and resource values.
- [`resourceValues(forKeys:fromBookmarkData:)`](resourcevalues(forkeys_frombookmarkdata_)~605790.md) — Returns the resource values for properties identified by a specified array of keys contained in specified bookmark data.
- [`writeBookmarkData(_:to:options:)`](writebookmarkdata(__to_options_)~c8e319.md) — Creates an alias file on disk at a specified location with specified bookmark data.
- [`stopAccessingSecurityScopedResource()`](stopaccessingsecurityscopedresource().md) — In an app that adopts App Sandbox, revokes access to the resource pointed to by a security-scoped URL.
- [`NSURL.BookmarkFileCreationOptions`](bookmarkfilecreationoptions.md) — Options used when creating file bookmark data
- [`NSURL.BookmarkCreationOptions`](bookmarkcreationoptions.md) — Options used when creating bookmark data.
- [`NSURL.BookmarkResolutionOptions`](bookmarkresolutionoptions.md) — Options used when resolving bookmark data.
