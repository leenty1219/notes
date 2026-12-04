---
title: "URLByResolvingBookmarkData:options:relativeToURL:bookmarkDataIsStale:error:"
path: /documentation/foundation/nsurl/urlbyresolvingbookmarkdata:options:relativetourl:bookmarkdataisstale:error:
url: https://developer.apple.com/documentation/foundation/nsurl/urlbyresolvingbookmarkdata:options:relativetourl:bookmarkdataisstale:error:
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLByResolvingBookmarkData:options:relativeToURL:bookmarkDataIsStale:error:

*Type Method*

Returns a new URL made by resolving bookmark data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) URLByResolvingBookmarkData:(NSData *) bookmarkData options:(NSURLBookmarkResolutionOptions) options relativeToURL:(NSURL *) relativeURL bookmarkDataIsStale:(BOOL *) isStale error:(NSError **) error;
```

## Parameters

- `bookmarkData`: The bookmark data the URL is derived from.
- `options`: Options taken into account when resolving the bookmark data.

  To resolve a security-scoped bookmark to support App Sandbox, you must include (by way of bitwise `OR` operators with any other options in this parameter) the [`withSecurityScope`](bookmarkresolutionoptions/withsecurityscope.md) option.
- `relativeURL`: The base URL that the bookmark data is relative to.

  If you are resolving a security-scoped bookmark to obtain a security-scoped URL, use this parameter as follows:

  - To resolve an app-scoped bookmark, use a value of `nil`.
- To resolve a document-scoped bookmark, use the *absolute* path (despite this parameter’s name) to the document from which you retrieved the bookmark.

  App Sandbox does not restrict which URL values may be passed to this parameter.
- `isStale`: On return, if [`true`](../../swift/true.md), the bookmark data is stale. Your app should create a new bookmark using the returned URL and use it in place of any stored copies of the existing bookmark.
- `error`: The error that occurred in the case that the URL cannot be created.

## Return Value

A new URL made by resolving `bookmarkData`.

## Discussion

This method fails if the original file or directory could not be located or is on a volume that could not be mounted. If this method fails, you can use the [`resourceValues(forKeys:fromBookmarkData:)`](resourcevalues(forkeys_frombookmarkdata_)~605790.md) method to obtain information about the bookmark, such as the last known path ([`pathKey`](../urlresourcekey/pathkey.md)) to help the user decide how to proceed.

To obtain a security-scoped URL from a security-scoped bookmark, call this method using the [`withSecurityScope`](bookmarkresolutionoptions/withsecurityscope.md) option. In addition, to use security scope, you must first have enabled the appropriate entitlements for your app, as described in [Enabling Security-Scoped Bookmark and URL Access](https://developer.apple.com/library/archive/documentation/Miscellaneous/Reference/EntitlementKeyReference/Chapters/EnablingAppSandbox.html#//apple_ref/doc/uid/TP40011195-CH4-SW18).

To then obtain access to the file-system resource pointed to by a security-scoped URL (in other words, to bring the resource into your app’s sandbox), call the [`startAccessingSecurityScopedResource()`](startaccessingsecurityscopedresource().md) method (or its Core Foundation equivalent, the [`CFURLStartAccessingSecurityScopedResource(_:)`](../../corefoundation/cfurlstartaccessingsecurityscopedresource(__)~b08613.md) function) on the URL.

For an app-scoped bookmark, no sandboxed app other than the one that created the bookmark can obtain access to the file-system resource that the URL (obtained from the bookmark) points to.

For a document-scoped bookmark, any sandboxed app that has access to the bookmark data itself, and has access to the document that owns the bookmark, can obtain access to the resource.

> **Version note**
>
>  Security-scoped bookmarks are not available in versions of macOS prior to OS X v10.7.3.

## See Also

### Related Documentation

- [`bookmarkData(options:includingResourceValuesForKeys:relativeTo:)`](bookmarkdata(options_includingresourcevaluesforkeys_relativeto_)~9760a9.md) — Returns a bookmark for the URL, created with specified options and resource values.

### Creating a URL object

- [`URLWithString:`](urlwithstring_~4ea8c7.md) — Creates and returns an NSURL object initialized with a provided URL string.
- [`init(string:)`](init(string_)~61b880.md) — Initializes an NSURL object with a provided URL string.
- [`URLWithString:encodingInvalidCharacters:`](urlwithstring_encodinginvalidcharacters_~94a4b1.md) — Creates and returns an instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`init(string:encodingInvalidCharacters:)`](init(string_encodinginvalidcharacters_)~f15d0d.md) — Creates an instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`URLWithString:relativeToURL:`](urlwithstring_relativetourl_~3dbfb4.md) — Creates and returns an NSURL object initialized with a base URL and a relative string.
- [`init(string:relativeTo:)`](init(string_relativeto_)~93cfde.md) — Initializes an NSURL object with a base URL and a relative string.
- [`fileURL(withPath:isDirectory:)`](fileurl(withpath_isdirectory_)~66d88c.md) — Initializes and returns a newly created NSURL object as a file URL with a specified path.
- [`init(fileURLWithPath:isDirectory:)`](init(fileurlwithpath_isdirectory_)~a9cd6e.md) — Initializes a newly created NSURL referencing the local file or directory at `path`.
- [`fileURL(withPath:relativeTo:)`](fileurl(withpath_relativeto_)~f9a848.md) — Initializes and returns a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`init(fileURLWithPath:relativeTo:)`](init(fileurlwithpath_relativeto_)~74eef8.md) — Initializes a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`fileURL(withPath:isDirectory:relativeTo:)`](fileurl(withpath_isdirectory_relativeto_)~931e12.md) — Initializes and returns a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`init(fileURLWithPath:isDirectory:relativeTo:)`](init(fileurlwithpath_isdirectory_relativeto_)~d46a95.md) — Initializes a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`fileURL(withPath:)`](fileurl(withpath_)~e69fcf.md) — Initializes and returns a newly created NSURL object as a file URL with a specified path.
- [`init(fileURLWithPath:)`](init(fileurlwithpath_)~f08a56.md) — Initializes a newly created NSURL referencing the local file or directory at `path`.
- [`fileURL(withPathComponents:)`](fileurl(withpathcomponents_)~f48d54.md) — Initializes and returns a newly created NSURL object as a file URL with specified path components.
