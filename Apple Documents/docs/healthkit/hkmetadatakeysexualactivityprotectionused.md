---
title: "HKMetadataKeySexualActivityProtectionUsed"
path: /documentation/healthkit/hkmetadatakeysexualactivityprotectionused
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeysexualactivityprotectionused
kind: var
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKMetadataKeySexualActivityProtectionUsed

*Global Variable*

A key that indicates whether protection was used during sexual activity. This metadata key can be used with [`sexualActivity`](hkcategorytypeidentifier/sexualactivity.md) category samples.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
let HKMetadataKeySexualActivityProtectionUsed: String
```

## Discussion

Set this key’s value to [`true`](../swift/true.md) if protection was used during sexual activity; otherwise, set it to [`false`](../swift/false.md).
