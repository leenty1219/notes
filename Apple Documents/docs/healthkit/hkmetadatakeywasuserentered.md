---
title: "HKMetadataKeyWasUserEntered"
path: /documentation/healthkit/hkmetadatakeywasuserentered
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeywasuserentered
kind: var
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKMetadataKeyWasUserEntered

*Global Variable*

A key that indicates whether the sample was entered by the user.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
let HKMetadataKeyWasUserEntered: String
```

## Discussion

Set this key’s value to [`true`](../swift/true.md) if the sample was entered by the user; otherwise, set it to [`false`](../swift/false.md).

## See Also

### General Keys

- [`HKMetadataKeyExternalUUID`](hkmetadatakeyexternaluuid.md) — A unique identifier for an HKObject that is set by its source.
- [`HKMetadataKeyTimeZone`](hkmetadatakeytimezone.md) — The user’s time zone when the HealthKit object was created.
- [`HKMetadataKeyQuantityClampedToLowerBound`](hkmetadatakeyquantityclampedtolowerbound.md)
- [`HKMetadataKeyQuantityClampedToUpperBound`](hkmetadatakeyquantityclampedtoupperbound.md)
