---
title: "generateFileReferenceURLs"
path: /documentation/corefoundation/cfurlenumeratoroptions/generatefilereferenceurls
url: https://developer.apple.com/documentation/corefoundation/cfurlenumeratoroptions/generatefilereferenceurls
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# generateFileReferenceURLs

*Type Property*

The enumerator generates file reference URLs instead of file path URLs.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var generateFileReferenceURLs: CFURLEnumeratorOptions { get }
```

## Discussion

This option applies only to volume enumerators.

## See Also

### Constants

- [`descendRecursively`](descendrecursively.md) — The enumerator recurses into each subdirectory enumerated.
- [`skipInvisibles`](skipinvisibles.md) — The enumerator skips “hidden” or “invisible” objects.
- [`skipPackageContents`](skippackagecontents.md) — The enumerator skips package directory contents.
- [`includeDirectoriesPreOrder`](includedirectoriespreorder.md) — If provided along with the [`descendRecursively`](descendrecursively.md) option, the recursive enumerator returns a directory’s URL before returning the URLs of the directory’s descendents.
- [`includeDirectoriesPostOrder`](includedirectoriespostorder.md) — If provided along with the [`descendRecursively`](descendrecursively.md) option, the recursive enumerator returns a directory’s URL after returning the URLs of the directory’s descendents.
