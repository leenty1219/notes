---
title: "CFURLCreateBookmarkDataFromAliasRecord(_:_:)"
path: /documentation/corefoundation/cfurlcreatebookmarkdatafromaliasrecord(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlcreatebookmarkdatafromaliasrecord(_:_:)
kind: func
module: Core Foundation
platforms: "macOS 10.6+ (deprecated 11.0)"
---

# CFURLCreateBookmarkDataFromAliasRecord(_:_:)

*Function*

Initializes and returns bookmark data derived from an alias record.

**Availability:** macOS 10.6+ (deprecated 11.0)

```swift
func CFURLCreateBookmarkDataFromAliasRecord(_ allocatorRef: CFAllocator!, _ aliasRecordDataRef: CFData!) -> Unmanaged<CFData>!
```

## Parameters

- `allocatorRef`: The allocator to use to allocate memory for the new `CFURL` object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `aliasRecordDataRef`: The alias record.

## Return Value

The bookmark data for the alias record.

## See Also

### Working with Bookmark Data

- [`CFURLCreateBookmarkData(_:_:_:_:_:_:)`](cfurlcreatebookmarkdata(____________)~31bd06.md) — Returns bookmark data for a URL, created with specified options and resource values.
- [`CFURLCreateBookmarkDataFromFile(_:_:_:)`](cfurlcreatebookmarkdatafromfile(______)~4edbde.md) — Initializes and returns bookmark data derived from a file pointed to by a specified URL.
- [`CFURLWriteBookmarkDataToFile(_:_:_:_:)`](cfurlwritebookmarkdatatofile(________)~4752e3.md) — Creates an alias file on disk at a specified location with specified bookmark data.
- [`CFURLStartAccessingSecurityScopedResource(_:)`](cfurlstartaccessingsecurityscopedresource(__)~b08613.md) — In an app that has adopted App Sandbox, makes the resource pointed to by a security-scoped URL available to the app.
- [`CFURLStopAccessingSecurityScopedResource(_:)`](cfurlstopaccessingsecurityscopedresource(__)~dc130d.md) — In an app that adopts App Sandbox, revokes access to the resource pointed to by a security-scoped URL.
