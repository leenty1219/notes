---
title: "isDiscardable"
path: /documentation/foundation/nsfileversion/isdiscardable
url: https://developer.apple.com/documentation/foundation/nsfileversion/isdiscardable
kind: property
module: Foundation
platforms: "macOS 10.7+"
---

# isDiscardable

*Instance Property*

A Boolean value that specifies whether the system can delete the associated file at some future time.

**Availability:** macOS 10.7+

```swift
var isDiscardable: Bool { get set }
```

## Discussion

Marking a file version as discardable gives the system the flexibility to reclaim the space, occupied by the associated file, at some future time. Do not, however, depend on the file being discarded.

After setting this property to [`true`](../../swift/true.md), do not set this property to [`false`](../../swift/false.md) again. Doing so causes the system to raise an exception. In addition, if you set this property to [`true`](../../swift/true.md) for the version of the file returned by the [`currentVersionOfItem(at:)`](currentversionofitem(at_)~a1bc59.md) method, the system raises an exception.

## See Also

### Related Documentation

- [`removeOtherVersionsOfItem(at:)`](removeotherversionsofitem(at_)~670240.md) — Removes all versions of a file, except the current one, from the version store.
- [`remove()`](remove().md) — Remove this version object and its associated file from the version store.

### Accessing the Version Information

- [`url`](url.md) — The URL identifying the location of the file associated with the file version object.
- [`localizedName`](localizedname.md) — The string containing the user-presentable name of the file version.
- [`localizedNameOfSavingComputer`](localizednameofsavingcomputer.md) — The user-presentable name of the computer on which the revision was saved.
- [`modificationDate`](modificationdate.md) — The modification date of the version.
- [`persistentIdentifier`](persistentidentifier.md) — The identifier for this version of the file.
