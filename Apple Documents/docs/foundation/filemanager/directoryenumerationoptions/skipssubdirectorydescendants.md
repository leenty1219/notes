---
title: "skipsSubdirectoryDescendants"
path: /documentation/foundation/filemanager/directoryenumerationoptions/skipssubdirectorydescendants
url: https://developer.apple.com/documentation/foundation/filemanager/directoryenumerationoptions/skipssubdirectorydescendants
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# skipsSubdirectoryDescendants

*Type Property*

An option to perform a shallow enumeration that doesn’t descend into directories.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var skipsSubdirectoryDescendants: FileManager.DirectoryEnumerationOptions { get }
```

## See Also

### Directory Enumeration Options

- [`skipsPackageDescendants`](skipspackagedescendants.md) — An option to treat packages like files and not descend into their contents.
- [`skipsHiddenFiles`](skipshiddenfiles.md) — An option to skip hidden files.
