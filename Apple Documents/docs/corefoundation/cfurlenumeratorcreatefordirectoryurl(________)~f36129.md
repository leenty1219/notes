---
title: "CFURLEnumeratorCreateForDirectoryURL(_:_:_:_:)"
path: /documentation/corefoundation/cfurlenumeratorcreatefordirectoryurl(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlenumeratorcreatefordirectoryurl(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFURLEnumeratorCreateForDirectoryURL(_:_:_:_:)

*Function*

Creates and returns a directory enumerator with provided enumerator behavior options and properties to be prefetched.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFURLEnumeratorCreateForDirectoryURL(_ alloc: CFAllocator!, _ directoryURL: CFURL!, _ option: CFURLEnumeratorOptions, _ propertyKeys: CFArray!) -> CFURLEnumerator!
```

## Parameters

- `alloc`: The memory allocator to use. If `NULL`, the default allocator is used.
- `directoryURL`: The URL of the directory to enumerate.
- `option`: A bit array of enumerator behavior options.
- `propertyKeys`: An array of file property keys to prefetch for each enumerated URL. Can be `NULL`.

## Return Value

The created directory enumerator.

## Discussion

Directory enumerators do not descend into subdirectories of `directoryURL` by default. To create a recursive enumerator, include the [`descendRecursively`](cfurlenumeratoroptions/descendrecursively.md) option in `options`.

Specifying prefetch properties allows the enumerator to optimize device access by using bulk operations. However, you should not prefetch properties that are not needed, because doing so may degrade performance.

The created directory enumerator generates URLs with the same type as `directoryURL`. If `directoryURL` is a file reference URL, then enumerated URLs are file reference URLs. If `directoryURL` is a file path URL, then enumerated URLs are file path URLs.

In some areas of the file system hierarchy, file reference URLs cannot be generated. The enumerator always generates file path URLs for these areas.

This function ignores the [`generateFileReferenceURLs`](cfurlenumeratoroptions/generatefilereferenceurls.md) option.

## See Also

### Related Documentation

- [`CFURLEnumeratorOptions`](cfurlenumeratoroptions.md) — Options for controlling enumerator behavior.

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
