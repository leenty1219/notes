---
title: "init(_:)"
path: /documentation/coredata/nslightweightmigrationstage/init(_:)
url: https://developer.apple.com/documentation/coredata/nslightweightmigrationstage/init(_:)
kind: init
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+, Swift 5.8+"
---

# init(_:)

*Initializer*

Creates a lightweight migration stage with the specified version checksums.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+, Swift 5.8+

```swift
convenience init(_ checksums: [String])
```

## Parameters

- `checksums`: The array of version checksums.

## Discussion

To determine an object model’s version checksum, use its [`versionChecksum`](../nsmanagedobjectmodel/versionchecksum.md) property. Alternatively, you can find the checksum in the versioned model’s `VersionInfo.plist` file or in Xcode’s build log.
