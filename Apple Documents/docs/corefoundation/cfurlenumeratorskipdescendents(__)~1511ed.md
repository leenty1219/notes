---
title: "CFURLEnumeratorSkipDescendents(_:)"
path: /documentation/corefoundation/cfurlenumeratorskipdescendents(_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlenumeratorskipdescendents(_:)
kind: func
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFURLEnumeratorSkipDescendents(_:)

*Function*

Tells a recursive enumerator not to descend into the directory at the URL that was returned by the most recent call to the [`CFURLEnumeratorGetNextURL(_:_:_:)`](cfurlenumeratorgetnexturl(______)~998766.md) function.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFURLEnumeratorSkipDescendents(_ enumerator: CFURLEnumerator!)
```

## Parameters

- `enumerator`: The enumerator.

## Discussion

A call to this function is ignored in the following cases:

- The [`CFURLEnumeratorGetNextURL(_:_:_:)`](cfurlenumeratorgetnexturl(______)~998766.md) function has never been called with this enumerator.
- The last URL returned by the [`CFURLEnumeratorGetNextURL(_:_:_:)`](cfurlenumeratorgetnexturl(______)~998766.md) function is not a directory.
- The enumerator is not a directory enumerator that was created with the [`descendRecursively`](cfurlenumeratoroptions/descendrecursively.md) option.

## See Also

### Functions

- [`CFAllocatorAllocateBytes(_:_:_:)`](cfallocatorallocatebytes(______)~0a1b49.md)
- [`CFAllocatorAllocateTyped(_:_:_:_:)`](cfallocatorallocatetyped(________)~4a40ab.md)
- [`CFAllocatorReallocateBytes(_:_:_:_:)`](cfallocatorreallocatebytes(________)~43e0a9.md)
- [`CFAllocatorReallocateTyped(_:_:_:_:_:)`](cfallocatorreallocatetyped(__________)~471e3a.md)
- [`CFAttributedStringGetBidiLevelsAndResolvedDirections(_:_:_:_:_:)`](cfattributedstringgetbidilevelsandresolveddirections(__________)~11e524.md)
- [`CFBundleCopyLocalizedStringForLocalizations(_:_:_:_:_:)`](cfbundlecopylocalizedstringforlocalizations(__________)~e705b2.md) — Returns a localized string from a bundle’s strings file.
- [`CFBundleIsArchitectureLoadable(_:)`](cfbundleisarchitectureloadable(__)~3adc46.md)
- [`CFBundleIsExecutableLoadable(_:)`](cfbundleisexecutableloadable(__)~56bca1.md)
- [`CFBundleIsExecutableLoadableForURL(_:)`](cfbundleisexecutableloadableforurl(__)~1556c1.md)
- [`CFCopyHomeDirectoryURL()`](cfcopyhomedirectoryurl().md)
- [`CFDateFormatterCreateISO8601Formatter(_:_:)`](cfdateformattercreateiso8601formatter(____)~bec715.md)
- [`CFFileSecurityClearProperties(_:_:)`](cffilesecurityclearproperties(____)~e74943.md) — Clears properties from a `CFFileSecurityRef` object.
- [`CFFileSecurityCopyAccessControlList(_:_:)`](cffilesecuritycopyaccesscontrollist(____)~317aa0.md) — Copies the access control list associated with a `CFFileSecurityRef` object.
- [`CFFileSecurityCopyGroupUUID(_:_:)`](cffilesecuritycopygroupuuid(____)~dc989c.md) — Copies the group UUID associated with a `CFFileSecurityRef` object.
- [`CFFileSecurityCopyOwnerUUID(_:_:)`](cffilesecuritycopyowneruuid(____)~80d8d0.md) — Copies the owner UUID associated with a `CFFileSecurityRef` object.
