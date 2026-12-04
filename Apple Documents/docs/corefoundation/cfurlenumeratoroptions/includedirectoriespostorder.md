---
title: "includeDirectoriesPostOrder"
path: /documentation/corefoundation/cfurlenumeratoroptions/includedirectoriespostorder
url: https://developer.apple.com/documentation/corefoundation/cfurlenumeratoroptions/includedirectoriespostorder
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# includeDirectoriesPostOrder

*Type Property*

If provided along with the [`descendRecursively`](descendrecursively.md) option, the recursive enumerator returns a directory’s URL after returning the URLs of the directory’s descendents.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var includeDirectoriesPostOrder: CFURLEnumeratorOptions { get }
```

## Discussion

A recursive post-order enumerator returns [`CFURLEnumeratorResult.directoryPostOrderSuccess`](../cfurlenumeratorresult/directorypostordersuccess.md) when it returns a directory’s URL after returning the directory’s descendents.

## See Also

### Constants

- [`descendRecursively`](descendrecursively.md) — The enumerator recurses into each subdirectory enumerated.
- [`skipInvisibles`](skipinvisibles.md) — The enumerator skips “hidden” or “invisible” objects.
- [`generateFileReferenceURLs`](generatefilereferenceurls.md) — The enumerator generates file reference URLs instead of file path URLs.
- [`skipPackageContents`](skippackagecontents.md) — The enumerator skips package directory contents.
- [`includeDirectoriesPreOrder`](includedirectoriespreorder.md) — If provided along with the [`descendRecursively`](descendrecursively.md) option, the recursive enumerator returns a directory’s URL before returning the URLs of the directory’s descendents.
