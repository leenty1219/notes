---
title: "descendRecursively"
path: /documentation/corefoundation/cfurlenumeratoroptions/descendrecursively
url: https://developer.apple.com/documentation/corefoundation/cfurlenumeratoroptions/descendrecursively
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# descendRecursively

*Type Property*

The enumerator recurses into each subdirectory enumerated.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var descendRecursively: CFURLEnumeratorOptions { get }
```

## Discussion

This option applies only to directory enumerators.

You can enumerate the directories that a recursive enumerator encounters in pre-order fashion, post-order fashion, or both, by providing a combination of the [`includeDirectoriesPreOrder`](includedirectoriespreorder.md) and [`includeDirectoriesPostOrder`](includedirectoriespostorder.md) options. If you provide neither option, the recursive enumerator behaves as if it was provided the [`includeDirectoriesPreOrder`](includedirectoriespreorder.md) option.

## See Also

### Constants

- [`skipInvisibles`](skipinvisibles.md) — The enumerator skips “hidden” or “invisible” objects.
- [`generateFileReferenceURLs`](generatefilereferenceurls.md) — The enumerator generates file reference URLs instead of file path URLs.
- [`skipPackageContents`](skippackagecontents.md) — The enumerator skips package directory contents.
- [`includeDirectoriesPreOrder`](includedirectoriespreorder.md) — If provided along with the [`descendRecursively`](descendrecursively.md) option, the recursive enumerator returns a directory’s URL before returning the URLs of the directory’s descendents.
- [`includeDirectoriesPostOrder`](includedirectoriespostorder.md) — If provided along with the [`descendRecursively`](descendrecursively.md) option, the recursive enumerator returns a directory’s URL after returning the URLs of the directory’s descendents.
