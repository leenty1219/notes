---
title: "CFURLCreateBookmarkDataFromFile(_:_:_:)"
path: /documentation/corefoundation/cfurlcreatebookmarkdatafromfile(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlcreatebookmarkdatafromfile(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFURLCreateBookmarkDataFromFile(_:_:_:)

*Function*

Initializes and returns bookmark data derived from a file pointed to by a specified URL.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFURLCreateBookmarkDataFromFile(_ allocator: CFAllocator!, _ fileURL: CFURL!, _ errorRef: UnsafeMutablePointer<Unmanaged<CFError>?>!) -> Unmanaged<CFData>!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new `CFURL` object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `fileURL`: The file URL.
- `errorRef`: The error that occurred in the case that the bookmark data cannot be created.

## Return Value

The bookmark data for the file, or `NULL` if an error occurs.

## See Also

### Working with Bookmark Data

- [`CFURLCreateBookmarkData(_:_:_:_:_:_:)`](cfurlcreatebookmarkdata(____________)~31bd06.md) — Returns bookmark data for a URL, created with specified options and resource values.
- [`CFURLCreateBookmarkDataFromAliasRecord(_:_:)`](cfurlcreatebookmarkdatafromaliasrecord(____)~5824ae.md) — Initializes and returns bookmark data derived from an alias record. *(deprecated)*
- [`CFURLWriteBookmarkDataToFile(_:_:_:_:)`](cfurlwritebookmarkdatatofile(________)~4752e3.md) — Creates an alias file on disk at a specified location with specified bookmark data.
- [`CFURLStartAccessingSecurityScopedResource(_:)`](cfurlstartaccessingsecurityscopedresource(__)~b08613.md) — In an app that has adopted App Sandbox, makes the resource pointed to by a security-scoped URL available to the app.
- [`CFURLStopAccessingSecurityScopedResource(_:)`](cfurlstopaccessingsecurityscopedresource(__)~dc130d.md) — In an app that adopts App Sandbox, revokes access to the resource pointed to by a security-scoped URL.
