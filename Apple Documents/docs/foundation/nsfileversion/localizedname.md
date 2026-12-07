---
title: "localizedName"
path: /documentation/foundation/nsfileversion/localizedname
url: https://developer.apple.com/documentation/foundation/nsfileversion/localizedname
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# localizedName

*Instance Property*

The string containing the user-presentable name of the file version.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var localizedName: String? { get }
```

## Discussion

When displaying different versions of a file to the user, you should present this string to the user instead of the version’s URL.

## See Also

### Accessing the Version Information

- [`url`](url.md) — The URL identifying the location of the file associated with the file version object.
- [`localizedNameOfSavingComputer`](localizednameofsavingcomputer.md) — The user-presentable name of the computer on which the revision was saved.
- [`modificationDate`](modificationdate.md) — The modification date of the version.
- [`persistentIdentifier`](persistentidentifier.md) — The identifier for this version of the file.
- [`isDiscardable`](isdiscardable.md) — A Boolean value that specifies whether the system can delete the associated file at some future time.
