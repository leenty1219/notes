---
title: "versionChecksums"
path: /documentation/coredata/nslightweightmigrationstage/versionchecksums
url: https://developer.apple.com/documentation/coredata/nslightweightmigrationstage/versionchecksums
kind: property
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# versionChecksums

*Instance Property*

The array of version checksums.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
var versionChecksums: [String] { get }
```

## Discussion

Core Data sets this property to the checksum you specify when creating the lightweight migration stage.
