---
title: "loadNibNamed:owner:"
path: /documentation/foundation/nsbundle/loadnibnamed:owner:
url: https://developer.apple.com/documentation/foundation/nsbundle/loadnibnamed:owner:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.8)"
---

# loadNibNamed:owner:

*Type Method*

Unarchives the contents of the nib file and links them to a specific owner object.

**Availability:** macOS 10.0+ (deprecated 10.8)

```occ
+ (BOOL) loadNibNamed:(NSString *) nibName owner:(id) owner;
```

## Parameters

- `nibName`: The name of the nib file, which need not include the `.nib` extension. The file name should not include path information. The object in the `owner` parameter determines the location in which to look for the nib file.
- `owner`: The object to assign as the nib File’s Owner. If the class of this object has an associated bundle, that bundle is searched for the specified nib file; otherwise, this method looks in the main bundle.

## Return Value

[`true`](../../swift/true.md) if the nib file was loaded successfully; otherwise, [`false`](../../swift/false.md).

## See Also

### Loading nib files

- [`loadNibNamed(_:owner:options:)`](../bundle/loadnibnamed(__owner_options_)~3dc30e.md) — Unarchives the contents of a nib file located in the receiver’s bundle.
- [`loadNibNamed(_:owner:topLevelObjects:)`](../bundle/loadnibnamed(__owner_toplevelobjects_)~86ab6a.md) — Loads a nib from the bundle with the specified file name and owner.
- [`loadNibFile:externalNameTable:withZone:`](loadnibfile_externalnametable_withzone_-c.type.method~605cc9.md) — Unarchives the contents of the nib file and links them to objects in your program. *(deprecated)*
- [`loadNibFile:externalNameTable:withZone:`](loadnibfile_externalnametable_withzone_-c.method~60f3ee.md) — Unarchives the contents of a nib file located in the receiver’s bundle. *(deprecated)*
