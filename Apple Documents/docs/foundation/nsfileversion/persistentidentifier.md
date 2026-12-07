---
title: "persistentIdentifier"
path: /documentation/foundation/nsfileversion/persistentidentifier
url: https://developer.apple.com/documentation/foundation/nsfileversion/persistentidentifier
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# persistentIdentifier

*Instance Property*

The identifier for this version of the file.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var persistentIdentifier: any NSCoding { get }
```

## Discussion

You can save the value of this property persistently and use it to recreate the version object later. When recreating the version object using the [`version(itemAt:forPersistentIdentifier:)`](version(itemat_forpersistentidentifier_)~7c74f0.md) method, the version object returned is equivalent to the current object.

## See Also

### Accessing the Version Information

- [`url`](url.md) — The URL identifying the location of the file associated with the file version object.
- [`localizedName`](localizedname.md) — The string containing the user-presentable name of the file version.
- [`localizedNameOfSavingComputer`](localizednameofsavingcomputer.md) — The user-presentable name of the computer on which the revision was saved.
- [`modificationDate`](modificationdate.md) — The modification date of the version.
- [`isDiscardable`](isdiscardable.md) — A Boolean value that specifies whether the system can delete the associated file at some future time.
