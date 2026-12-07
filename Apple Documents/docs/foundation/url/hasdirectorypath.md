---
title: "hasDirectoryPath"
path: /documentation/foundation/url/hasdirectorypath
url: https://developer.apple.com/documentation/foundation/url/hasdirectorypath
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 9.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# hasDirectoryPath

*Instance Property*

A Boolean that is true if the URL path represents a directory.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 9.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var hasDirectoryPath: Bool { get }
```

## See Also

### Working with file URLs

- [`isFileURL`](isfileurl.md) — A Boolean that is true if the scheme is `file:`.
- [`withUnsafeFileSystemRepresentation(_:)`](withunsafefilesystemrepresentation(__)~31c65b.md) — Passes the URL’s path in the file system representation to a closure.
- [`resolveSymlinksInPath()`](resolvesymlinksinpath().md) — Resolves any symlinks in the path of a file URL.
- [`resolvingSymlinksInPath()`](resolvingsymlinksinpath().md) — Resolves any symlinks in the path of a file URL.
- [`standardize()`](standardize().md) — Standardizes the path of a file URL.
