---
title: "loadNibFile:externalNameTable:withZone:"
path: /documentation/foundation/nsbundle/loadnibfile:externalnametable:withzone:-c.method
url: https://developer.apple.com/documentation/foundation/nsbundle/loadnibfile:externalnametable:withzone:-c.method
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.8)"
---

# loadNibFile:externalNameTable:withZone:

*Instance Method*

Unarchives the contents of a nib file located in the receiver’s bundle.

**Availability:** macOS 10.0+ (deprecated 10.8)

```occ
- (BOOL) loadNibFile:(NSString *) fileName externalNameTable:(NSDictionary *) context withZone:(NSZone *) zone;
```

## Parameters

- `fileName`: The name of the nib file, which need not include the `.nib` extension.
- `context`: A name table whose keys identify objects associated with your program or the nib file. The newly unarchived objects from the nib file use this table to connect to objects in your program. For example,  the nib file uses the object associated with the `NSNibOwner` constant as the nib file’s owning object. If you associate an empty `NSMutableArray` object with the `NSNibTopLevelObjects` constant, on output, the array contains the top level objects from the nib file. For descriptions of these constants, see [`NSNib`](../../appkit/nsnib.md).
- `zone`: The memory zone in which to allocate the nib file objects.

## Return Value

[`true`](../../swift/true.md) if the nib file was loaded successfully; otherwise, [`false`](../../swift/false.md).

## Discussion

This method searches the language-specific project (`.lproj`) directories for the specified nib file. If the file is not there, it searches the bundle’s `Resources` directory for a non-localized version of the file.

## See Also

### Loading nib files

- [`loadNibNamed(_:owner:options:)`](../bundle/loadnibnamed(__owner_options_)~3dc30e.md) — Unarchives the contents of a nib file located in the receiver’s bundle.
- [`loadNibNamed(_:owner:topLevelObjects:)`](../bundle/loadnibnamed(__owner_toplevelobjects_)~86ab6a.md) — Loads a nib from the bundle with the specified file name and owner.
- [`loadNibNamed:owner:`](loadnibnamed_owner_~bd92ca.md) — Unarchives the contents of the nib file and links them to a specific owner object. *(deprecated)*
- [`loadNibFile:externalNameTable:withZone:`](loadnibfile_externalnametable_withzone_-c.type.method~605cc9.md) — Unarchives the contents of the nib file and links them to objects in your program. *(deprecated)*
