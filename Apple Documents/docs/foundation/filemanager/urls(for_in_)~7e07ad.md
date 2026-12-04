---
title: "urls(for:in:)"
path: /documentation/foundation/filemanager/urls(for:in:)
url: https://developer.apple.com/documentation/foundation/filemanager/urls(for:in:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urls(for:in:)

*Instance Method*

Returns an array of URLs for the specified common directory in the requested domains.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func urls(for directory: FileManager.SearchPathDirectory, in domainMask: FileManager.SearchPathDomainMask) -> [URL]
```

## Parameters

- `directory`: The search path directory. The supported values are described in [`FileManager.SearchPathDirectory`](searchpathdirectory.md).
- `domainMask`: The file system domain to search. The value for this parameter is one or more of the constants described in [`FileManager.SearchPathDomainMask`](searchpathdomainmask.md).

## Return Value

An array of [`NSURL`](../nsurl.md) objects identifying the requested directories. The directories are ordered according to the order of the domain mask constants, with items in the user domain first and items in the system domain last.

## Mentioned in

- [Using the file system effectively](../using-the-file-system-effectively.md)

## Discussion

This method is intended to locate known and common directories in the system. For example, setting the directory to [`FileManager.SearchPathDirectory.applicationDirectory`](searchpathdirectory/applicationdirectory.md), will return the Applications directories in the requested domain. There are a number of common directories available in the [`FileManager.SearchPathDirectory`](searchpathdirectory.md), including: [`FileManager.SearchPathDirectory.desktopDirectory`](searchpathdirectory/desktopdirectory.md), [`FileManager.SearchPathDirectory.applicationSupportDirectory`](searchpathdirectory/applicationsupportdirectory.md), and many more.

## See Also

### Locating system directories

- [`url(for:in:appropriateFor:create:)`](url(for_in_appropriatefor_create_)~976d40.md) — Locates and optionally creates the specified common directory in a domain.
- [`NSSearchPathForDirectoriesInDomains(_:_:_:)`](../nssearchpathfordirectoriesindomains(______)~97a2d3.md) — Creates a list of directory search paths.
- [`NSOpenStepRootDirectory()`](../nsopensteprootdirectory().md) — Returns the root directory of the user’s system.
