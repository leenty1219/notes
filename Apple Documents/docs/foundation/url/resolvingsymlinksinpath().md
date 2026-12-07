---
title: "resolvingSymlinksInPath()"
path: /documentation/foundation/url/resolvingsymlinksinpath()
url: https://developer.apple.com/documentation/foundation/url/resolvingsymlinksinpath()
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# resolvingSymlinksInPath()

*Instance Method*

Resolves any symlinks in the path of a file URL.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func resolvingSymlinksInPath() -> URL
```

## Discussion

If the `isFileURL` is false, this method returns `self`.

## See Also

### Working with file URLs

- [`isFileURL`](isfileurl.md) — A Boolean that is true if the scheme is `file:`.
- [`hasDirectoryPath`](hasdirectorypath.md) — A Boolean that is true if the URL path represents a directory.
- [`withUnsafeFileSystemRepresentation(_:)`](withunsafefilesystemrepresentation(__)~31c65b.md) — Passes the URL’s path in the file system representation to a closure.
- [`resolveSymlinksInPath()`](resolvesymlinksinpath().md) — Resolves any symlinks in the path of a file URL.
- [`standardize()`](standardize().md) — Standardizes the path of a file URL.
