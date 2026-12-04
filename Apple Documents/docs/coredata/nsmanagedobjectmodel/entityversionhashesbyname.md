---
title: "entityVersionHashesByName"
path: /documentation/coredata/nsmanagedobjectmodel/entityversionhashesbyname
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodel/entityversionhashesbyname
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# entityVersionHashesByName

*Instance Property*

The dictionary of the model’s entity names and their corresponding version hashes.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var entityVersionHashesByName: [String : Data] { get }
```

## Discussion

Core Data use the dictionary of version hash information is to determine schema compatibility.

## See Also

### Versioning and migrating entities

- [`versionChecksum`](versionchecksum.md) — The Base64-encoded 128-bit model version hash.
- [`versionIdentifiers`](versionidentifiers.md) — The set of developer-defined version identifiers for the object model.
- [`isConfiguration(withName:compatibleWithStoreMetadata:)`](isconfiguration(withname_compatiblewithstoremetadata_)~669a03.md) — Returns a Boolean value that indicates whether a given configuration in the model is compatible with given metadata from a persistent store.
