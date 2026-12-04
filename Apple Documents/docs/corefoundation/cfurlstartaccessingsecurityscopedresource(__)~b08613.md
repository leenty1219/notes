---
title: "CFURLStartAccessingSecurityScopedResource(_:)"
path: /documentation/corefoundation/cfurlstartaccessingsecurityscopedresource(_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlstartaccessingsecurityscopedresource(_:)
kind: func
module: Core Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFURLStartAccessingSecurityScopedResource(_:)

*Function*

In an app that has adopted App Sandbox, makes the resource pointed to by a security-scoped URL available to the app.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFURLStartAccessingSecurityScopedResource(_ url: CFURL!) -> Bool
```

## Parameters

- `url`: The security-scoped URL that points to the file-system resource you want to access.

## Return Value

`true` if the request to access the resource succeeded; otherwise, `false`.

## Discussion

When you obtain a security-scoped URL, such as by resolving a security-scoped bookmark, you cannot immediately use the resource it points to. To make the resource available to your app, by way of adding its location to your app’s sandbox, call this function (or its Cocoa equivalent, [`startAccessingSecurityScopedResource()`](../foundation/nsurl/startaccessingsecurityscopedresource().md)) on the security-scoped URL.

Calls to the [`CFURLStartAccessingSecurityScopedResource(_:)`](cfurlstartaccessingsecurityscopedresource(__)~b08613.md) function (or its Cocoa equivalent) are nestable on a per-process basis. This means that if your app calls the `start` method on a URL twice, to fully relinquish access to the referenced resource you must call the corresponding `stop` method twice.

> **Warning**
>
>  You must balance every call to the [`CFURLStartAccessingSecurityScopedResource(_:)`](cfurlstartaccessingsecurityscopedresource(__)~b08613.md) method with a corresponding call to the [`CFURLStopAccessingSecurityScopedResource(_:)`](cfurlstopaccessingsecurityscopedresource(__)~dc130d.md) method. If you fail to relinquish your access when you no longer need a file-system resource, your app leaks kernel resources. If sufficient kernel resources are leaked, your app loses its ability to add file-system locations to its sandbox, such as via Powerbox or security-scoped bookmarks, until relaunched.

> **Version note**
>
>  Security-scoped bookmarks are not available in versions of macOS prior to OS X v10.7.3.

## See Also

### Working with Bookmark Data

- [`CFURLCreateBookmarkData(_:_:_:_:_:_:)`](cfurlcreatebookmarkdata(____________)~31bd06.md) — Returns bookmark data for a URL, created with specified options and resource values.
- [`CFURLCreateBookmarkDataFromAliasRecord(_:_:)`](cfurlcreatebookmarkdatafromaliasrecord(____)~5824ae.md) — Initializes and returns bookmark data derived from an alias record. *(deprecated)*
- [`CFURLCreateBookmarkDataFromFile(_:_:_:)`](cfurlcreatebookmarkdatafromfile(______)~4edbde.md) — Initializes and returns bookmark data derived from a file pointed to by a specified URL.
- [`CFURLWriteBookmarkDataToFile(_:_:_:_:)`](cfurlwritebookmarkdatatofile(________)~4752e3.md) — Creates an alias file on disk at a specified location with specified bookmark data.
- [`CFURLStopAccessingSecurityScopedResource(_:)`](cfurlstopaccessingsecurityscopedresource(__)~dc130d.md) — In an app that adopts App Sandbox, revokes access to the resource pointed to by a security-scoped URL.
