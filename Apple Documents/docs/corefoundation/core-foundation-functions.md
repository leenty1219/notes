---
title: "Core Foundation Functions"
path: /documentation/corefoundation/core-foundation-functions
url: https://developer.apple.com/documentation/corefoundation/core-foundation-functions
kind: collectionGroup
module: Core Foundation
---

# Core Foundation Functions

*API Collection*

## Topics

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
- [`CFFileSecurityCreate(_:)`](cffilesecuritycreate(__)~994a91.md) — Creates a `CFFileSecurityRef` object.
- [`CFFileSecurityCreateCopy(_:_:)`](cffilesecuritycreatecopy(____)~4841ae.md) — Creates a copy of a `CFFileSecurityRef` object.
- [`CFFileSecurityGetGroup(_:_:)`](cffilesecuritygetgroup(____)~e408d1.md) — Gets the group ID associated with a `CFFileSecurityRef` object
- [`CFFileSecurityGetMode(_:_:)`](cffilesecuritygetmode(____)~914bf9.md) — Gets the file mode associated with a `CFFileSecurityRef` object.
- [`CFFileSecurityGetOwner(_:_:)`](cffilesecuritygetowner(____)~ce9967.md) — Gets the owner ID associated with a `CFFileSecurityRef` object.
- [`CFFileSecurityGetTypeID()`](cffilesecuritygettypeid().md) — Returns the type identifier for the `CFFileSecurityRef` opaque type.
- [`CFFileSecuritySetAccessControlList(_:_:)`](cffilesecuritysetaccesscontrollist(____)~1dc2e3.md) — Sets the access control list associated with a `CFFileSecurityRef` object.
- [`CFFileSecuritySetGroup(_:_:)`](cffilesecuritysetgroup(____)~ea19aa.md) — Sets the group ID associated with a `CFFileSecurityRef` object.
- [`CFFileSecuritySetGroupUUID(_:_:)`](cffilesecuritysetgroupuuid(____)~4b26c6.md) — Sets the group UUID associated with a `CFFileSecurityRef` object.
- [`CFFileSecuritySetMode(_:_:)`](cffilesecuritysetmode(____)~ce5396.md) — Sets the file mode associated with a `CFFileSecurityRef` object.
- [`CFFileSecuritySetOwner(_:_:)`](cffilesecuritysetowner(____)~dfdf3e.md) — Sets the owner ID associated with a `CFFileSecurityRef` object.
- [`CFFileSecuritySetOwnerUUID(_:_:)`](cffilesecuritysetowneruuid(____)~3fca32.md) — Sets the owner UUID associated with a `CFFileSecurityRef` object.
- [`CFReadStreamCopyDispatchQueue(_:)`](cfreadstreamcopydispatchqueue(__)~863449.md)
- [`CFReadStreamSetDispatchQueue(_:_:)`](cfreadstreamsetdispatchqueue(____)~66cdb1.md)
- [`CFRunLoopTimerGetTolerance(_:)`](cfrunlooptimergettolerance(__)~d2067d.md)
- [`CFRunLoopTimerSetTolerance(_:_:)`](cfrunlooptimersettolerance(____)~578f56.md)
- [`CFURLEnumeratorCreateForDirectoryURL(_:_:_:_:)`](cfurlenumeratorcreatefordirectoryurl(________)~f36129.md) — Creates and returns a directory enumerator with provided enumerator behavior options and properties to be prefetched.
- [`CFURLEnumeratorCreateForMountedVolumes(_:_:_:)`](cfurlenumeratorcreateformountedvolumes(______)~ec567b.md) — Creates and returns a volume enumerator with provided enumerator behavior options and properties to be prefetched.
- [`CFURLEnumeratorGetDescendentLevel(_:)`](cfurlenumeratorgetdescendentlevel(__)~1f095e.md) — Returns the number of levels a recursive directory enumerator has descended.
- [`CFURLEnumeratorGetNextURL(_:_:_:)`](cfurlenumeratorgetnexturl(______)~998766.md) — Advances an enumerator to the next URL.
- [`CFURLEnumeratorGetSourceDidChange(_:)`](cfurlenumeratorgetsourcedidchange(__)~d373b5.md) — This function is unimplemented, so it performs no operation. *(deprecated)*
- [`CFURLEnumeratorGetTypeID()`](cfurlenumeratorgettypeid().md) — Returns the opaque type identifier for the CFURLEnumerator opaque type.
- [`CFURLEnumeratorSkipDescendents(_:)`](cfurlenumeratorskipdescendents(__)~1511ed.md) — Tells a recursive enumerator not to descend into the directory at the URL that was returned by the most recent call to the [`CFURLEnumeratorGetNextURL(_:_:_:)`](cfurlenumeratorgetnexturl(______)~998766.md) function.
- [`CFURLIsFileReferenceURL(_:)`](cfurlisfilereferenceurl(__)~986a9f.md)
- [`CFWriteStreamCopyDispatchQueue(_:)`](cfwritestreamcopydispatchqueue(__)~74b2b7.md)
- [`CFWriteStreamSetDispatchQueue(_:_:)`](cfwritestreamsetdispatchqueue(____)~1472a8.md)

## See Also

### Reference

- [CFStream](cfstream.md)
- [Core Foundation Structures](core-foundation-structures.md)
- [Core Foundation Enumerations](core-foundation-enumerations.md)
- [Core Foundation Constants](core-foundation-constants.md)
- [Core Foundation Data Types](core-foundation-data-types.md)
- [Core Foundation Macros](corefoundation-macros.md)
