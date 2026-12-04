---
title: "skipInvisibles"
path: /documentation/corefoundation/cfurlenumeratoroptions/skipinvisibles
url: https://developer.apple.com/documentation/corefoundation/cfurlenumeratoroptions/skipinvisibles
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# skipInvisibles

*Type Property*

The enumerator skips “hidden” or “invisible” objects.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var skipInvisibles: CFURLEnumeratorOptions { get }
```

## See Also

### Constants

- [`descendRecursively`](descendrecursively.md) — The enumerator recurses into each subdirectory enumerated.
- [`generateFileReferenceURLs`](generatefilereferenceurls.md) — The enumerator generates file reference URLs instead of file path URLs.
- [`skipPackageContents`](skippackagecontents.md) — The enumerator skips package directory contents.
- [`includeDirectoriesPreOrder`](includedirectoriespreorder.md) — If provided along with the [`descendRecursively`](descendrecursively.md) option, the recursive enumerator returns a directory’s URL before returning the URLs of the directory’s descendents.
- [`includeDirectoriesPostOrder`](includedirectoriespostorder.md) — If provided along with the [`descendRecursively`](descendrecursively.md) option, the recursive enumerator returns a directory’s URL after returning the URLs of the directory’s descendents.
