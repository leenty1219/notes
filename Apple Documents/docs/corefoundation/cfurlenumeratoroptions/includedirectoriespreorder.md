---
title: "includeDirectoriesPreOrder"
path: /documentation/corefoundation/cfurlenumeratoroptions/includedirectoriespreorder
url: https://developer.apple.com/documentation/corefoundation/cfurlenumeratoroptions/includedirectoriespreorder
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# includeDirectoriesPreOrder

*Type Property*

If provided along with the [`descendRecursively`](descendrecursively.md) option, the recursive enumerator returns a directory’s URL before returning the URLs of the directory’s descendents.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var includeDirectoriesPreOrder: CFURLEnumeratorOptions { get }
```

## See Also

### Constants

- [`descendRecursively`](descendrecursively.md) — The enumerator recurses into each subdirectory enumerated.
- [`skipInvisibles`](skipinvisibles.md) — The enumerator skips “hidden” or “invisible” objects.
- [`generateFileReferenceURLs`](generatefilereferenceurls.md) — The enumerator generates file reference URLs instead of file path URLs.
- [`skipPackageContents`](skippackagecontents.md) — The enumerator skips package directory contents.
- [`includeDirectoriesPostOrder`](includedirectoriespostorder.md) — If provided along with the [`descendRecursively`](descendrecursively.md) option, the recursive enumerator returns a directory’s URL after returning the URLs of the directory’s descendents.
