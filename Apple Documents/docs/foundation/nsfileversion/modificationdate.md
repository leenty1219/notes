---
title: "modificationDate"
path: /documentation/foundation/nsfileversion/modificationdate
url: https://developer.apple.com/documentation/foundation/nsfileversion/modificationdate
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# modificationDate

*Instance Property*

The modification date of the version.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var modificationDate: Date? { get }
```

## Discussion

If the version has been deleted, this value is `nil`.

## See Also

### Accessing the Version Information

- [`url`](url.md) — The URL identifying the location of the file associated with the file version object.
- [`localizedName`](localizedname.md) — The string containing the user-presentable name of the file version.
- [`localizedNameOfSavingComputer`](localizednameofsavingcomputer.md) — The user-presentable name of the computer on which the revision was saved.
- [`persistentIdentifier`](persistentidentifier.md) — The identifier for this version of the file.
- [`isDiscardable`](isdiscardable.md) — A Boolean value that specifies whether the system can delete the associated file at some future time.
