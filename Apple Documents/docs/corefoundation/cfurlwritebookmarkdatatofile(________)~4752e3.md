---
title: "CFURLWriteBookmarkDataToFile(_:_:_:_:)"
path: /documentation/corefoundation/cfurlwritebookmarkdatatofile(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlwritebookmarkdatatofile(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFURLWriteBookmarkDataToFile(_:_:_:_:)

*Function*

Creates an alias file on disk at a specified location with specified bookmark data.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFURLWriteBookmarkDataToFile(_ bookmarkRef: CFData!, _ fileURL: CFURL!, _ options: CFURLBookmarkFileCreationOptions, _ errorRef: UnsafeMutablePointer<Unmanaged<CFError>?>!) -> Bool
```

## Parameters

- `bookmarkRef`: The bookmark data containing information for the alias file.
- `fileURL`: The desired location of the alias file.
- `options`: Options taken into account when creating the alias file.
- `errorRef`: The error that occurred in the case that the alias file cannot be created.

## Return Value

`true` if the alias file is successfully created; otherwise, `false`.

## See Also

### Working with Bookmark Data

- [`CFURLCreateBookmarkData(_:_:_:_:_:_:)`](cfurlcreatebookmarkdata(____________)~31bd06.md) — Returns bookmark data for a URL, created with specified options and resource values.
- [`CFURLCreateBookmarkDataFromAliasRecord(_:_:)`](cfurlcreatebookmarkdatafromaliasrecord(____)~5824ae.md) — Initializes and returns bookmark data derived from an alias record. *(deprecated)*
- [`CFURLCreateBookmarkDataFromFile(_:_:_:)`](cfurlcreatebookmarkdatafromfile(______)~4edbde.md) — Initializes and returns bookmark data derived from a file pointed to by a specified URL.
- [`CFURLStartAccessingSecurityScopedResource(_:)`](cfurlstartaccessingsecurityscopedresource(__)~b08613.md) — In an app that has adopted App Sandbox, makes the resource pointed to by a security-scoped URL available to the app.
- [`CFURLStopAccessingSecurityScopedResource(_:)`](cfurlstopaccessingsecurityscopedresource(__)~dc130d.md) — In an app that adopts App Sandbox, revokes access to the resource pointed to by a security-scoped URL.
