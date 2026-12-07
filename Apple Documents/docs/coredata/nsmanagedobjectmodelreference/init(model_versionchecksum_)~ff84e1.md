---
title: "init(model:versionChecksum:)"
path: /documentation/coredata/nsmanagedobjectmodelreference/init(model:versionchecksum:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodelreference/init(model:versionchecksum:)
kind: init
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(model:versionChecksum:)

*Initializer*

Creates an object model reference for the specified model.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
init(model: NSManagedObjectModel, versionChecksum: String)
```

## Parameters

- `model`: The managed object model.
- `versionChecksum`: The checksum of the object model’s version.

## Discussion

To determine an object model’s version checksum, use its [`versionChecksum`](../nsmanagedobjectmodel/versionchecksum.md) property. Alternatively, you can find the checksum in the versioned model’s `VersionInfo.plist` file or in Xcode’s build log.

## See Also

### Creating a reference

- [`init(fileURL:versionChecksum:)`](init(fileurl_versionchecksum_)~a74718.md) — Creates an object model reference for the model at the specified file URL.
- [`init(name:in:versionChecksum:)`](init(name_in_versionchecksum_)~a123a3.md) — Creates an object model reference for the named model in the specified bundle.
- [`init(entityVersionHashes:in:versionChecksum:)`](init(entityversionhashes_in_versionchecksum_)~17ecf4.md) — Creates an object model reference with the entities corresponding to the specified entity version hashes.
