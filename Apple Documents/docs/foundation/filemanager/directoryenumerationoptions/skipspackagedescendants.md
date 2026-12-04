---
title: "skipsPackageDescendants"
path: /documentation/foundation/filemanager/directoryenumerationoptions/skipspackagedescendants
url: https://developer.apple.com/documentation/foundation/filemanager/directoryenumerationoptions/skipspackagedescendants
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# skipsPackageDescendants

*Type Property*

An option to treat packages like files and not descend into their contents.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var skipsPackageDescendants: FileManager.DirectoryEnumerationOptions { get }
```

## See Also

### Directory Enumeration Options

- [`skipsSubdirectoryDescendants`](skipssubdirectorydescendants.md) — An option to perform a shallow enumeration that doesn’t descend into directories.
- [`skipsHiddenFiles`](skipshiddenfiles.md) — An option to skip hidden files.
