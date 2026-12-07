---
title: "CFURLEnumeratorGetNextURL(_:_:_:)"
path: /documentation/corefoundation/cfurlenumeratorgetnexturl(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlenumeratorgetnexturl(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFURLEnumeratorGetNextURL(_:_:_:)

*Function*

Advances an enumerator to the next URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFURLEnumeratorGetNextURL(_ enumerator: CFURLEnumerator!, _ url: UnsafeMutablePointer<Unmanaged<CFURL>?>!, _ error: UnsafeMutablePointer<Unmanaged<CFError>?>!) -> CFURLEnumeratorResult
```

## Parameters

- `enumerator`: The enumerator.
- `url`: Contains the next URL if this function returns [`CFURLEnumeratorResult.success`](cfurlenumeratorresult/success.md).
- `error`: Contains error information if this function returns [`CFURLEnumeratorResult.error`](cfurlenumeratorresult/error.md). Error information is retained and must be released. Can be `NULL`.

## Return Value

The result of advancing the enumerator.

## Discussion

If this function returns [`CFURLEnumeratorResult.end`](cfurlenumeratorresult/end.md), the enumeration has finished.

A return value of [`CFURLEnumeratorResult.error`](cfurlenumeratorresult/error.md) does not imply that the enumeration has finished.

If this function returns [`CFURLEnumeratorResult.error`](cfurlenumeratorresult/error.md), the user info dictionary of `error` is populated with the following entries (when possible):

- The [`kCFErrorUnderlyingErrorKey`](kcferrorunderlyingerrorkey.md) entry is populated with the underlying error if the underlying error is not in the [`kCFErrorDomainCocoa`](kcferrordomaincocoa.md) domain.
- The [`NSURLErrorKey`](../foundation/nsurlerrorkey.md) entry is populated with the URL that caused the error, as a [`CFURL`](cfurl.md) object.
- The [`NSFilePathErrorKey`](../foundation/nsfilepatherrorkey.md) entry is populated with the file path that caused the error, as a [`CFString`](cfstring.md) object.

## See Also

### Related Documentation

- [`CFURLEnumeratorResult`](cfurlenumeratorresult.md) — Result codes from the [`CFURLEnumeratorGetNextURL(_:_:_:)`](cfurlenumeratorgetnexturl(______)~998766.md) function.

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
