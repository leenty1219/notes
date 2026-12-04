---
title: "CFStringCreateStringWithValidatedFormat"
path: /documentation/corefoundation/cfstringcreatestringwithvalidatedformat
url: https://developer.apple.com/documentation/corefoundation/cfstringcreatestringwithvalidatedformat
kind: func
module: Core Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 8.0+, visionOS 1.0+, watchOS 8.0+"
---

# CFStringCreateStringWithValidatedFormat

*Function*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 8.0+, visionOS 1.0+, watchOS 8.0+

```occ
extern CFStringRefCFStringCreateStringWithValidatedFormat(CFAllocatorRef alloc, CFDictionaryRef formatOptions, CFStringRef validFormatSpecifiers, CFStringRef format, CFErrorRef*errorPtr, ...);
```

## See Also

### Functions

- [`CFAllocatorAllocateBytes(_:_:_:)`](cfallocatorallocatebytes(______)~0a1b49.md)
- [`CFAllocatorAllocateTyped(_:_:_:_:)`](cfallocatorallocatetyped(________)~4a40ab.md)
- [`CFAllocatorReallocateBytes(_:_:_:_:)`](cfallocatorreallocatebytes(________)~43e0a9.md)
- [`CFAllocatorReallocateTyped(_:_:_:_:_:)`](cfallocatorreallocatetyped(__________)~471e3a.md)
- [`CFAttributedStringGetBidiLevelsAndResolvedDirections(_:_:_:_:_:)`](cfattributedstringgetbidilevelsandresolveddirections(__________)~11e524.md)
- [`CFAutorelease`](cfautorelease.md)
- [`CFBundleCopyLocalizedStringForLocalizations(_:_:_:_:_:)`](cfbundlecopylocalizedstringforlocalizations(__________)~e705b2.md) — Returns a localized string from a bundle’s strings file.
- [`CFBundleIsArchitectureLoadable(_:)`](cfbundleisarchitectureloadable(__)~3adc46.md)
- [`CFBundleIsExecutableLoadable(_:)`](cfbundleisexecutableloadable(__)~56bca1.md)
- [`CFBundleIsExecutableLoadableForURL(_:)`](cfbundleisexecutableloadableforurl(__)~1556c1.md)
- [`CFCopyHomeDirectoryURL()`](cfcopyhomedirectoryurl().md)
- [`CFDateFormatterCreateISO8601Formatter(_:_:)`](cfdateformattercreateiso8601formatter(____)~bec715.md)
- [`CFFileSecurityClearProperties(_:_:)`](cffilesecurityclearproperties(____)~e74943.md) — Clears properties from a `CFFileSecurityRef` object.
- [`CFFileSecurityCopyAccessControlList(_:_:)`](cffilesecuritycopyaccesscontrollist(____)~317aa0.md) — Copies the access control list associated with a `CFFileSecurityRef` object.
- [`CFFileSecurityCopyGroupUUID(_:_:)`](cffilesecuritycopygroupuuid(____)~dc989c.md) — Copies the group UUID associated with a `CFFileSecurityRef` object.
