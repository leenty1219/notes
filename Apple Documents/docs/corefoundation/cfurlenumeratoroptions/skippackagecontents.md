---
title: "skipPackageContents"
path: /documentation/corefoundation/cfurlenumeratoroptions/skippackagecontents
url: https://developer.apple.com/documentation/corefoundation/cfurlenumeratoroptions/skippackagecontents
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# skipPackageContents

*Type Property*

The enumerator skips package directory contents.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var skipPackageContents: CFURLEnumeratorOptions { get }
```

## Discussion

This option applies only to directory enumerators.

## See Also

### Constants

- [`descendRecursively`](descendrecursively.md) — The enumerator recurses into each subdirectory enumerated.
- [`skipInvisibles`](skipinvisibles.md) — The enumerator skips “hidden” or “invisible” objects.
- [`generateFileReferenceURLs`](generatefilereferenceurls.md) — The enumerator generates file reference URLs instead of file path URLs.
- [`includeDirectoriesPreOrder`](includedirectoriespreorder.md) — If provided along with the [`descendRecursively`](descendrecursively.md) option, the recursive enumerator returns a directory’s URL before returning the URLs of the directory’s descendents.
- [`includeDirectoriesPostOrder`](includedirectoriespostorder.md) — If provided along with the [`descendRecursively`](descendrecursively.md) option, the recursive enumerator returns a directory’s URL after returning the URLs of the directory’s descendents.
