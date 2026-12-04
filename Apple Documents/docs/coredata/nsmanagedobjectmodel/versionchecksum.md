---
title: "versionChecksum"
path: /documentation/coredata/nsmanagedobjectmodel/versionchecksum
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodel/versionchecksum
kind: property
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# versionChecksum

*Instance Property*

The Base64-encoded 128-bit model version hash.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
var versionChecksum: String { get }
```

## Discussion

This value is also available in the versioned model’s `VersionInfo.plist` file and in Xcode’s build log.

## See Also

### Versioning and migrating entities

- [`versionIdentifiers`](versionidentifiers.md) — The set of developer-defined version identifiers for the object model.
- [`entityVersionHashesByName`](entityversionhashesbyname.md) — The dictionary of the model’s entity names and their corresponding version hashes.
- [`isConfiguration(withName:compatibleWithStoreMetadata:)`](isconfiguration(withname_compatiblewithstoremetadata_)~669a03.md) — Returns a Boolean value that indicates whether a given configuration in the model is compatible with given metadata from a persistent store.
