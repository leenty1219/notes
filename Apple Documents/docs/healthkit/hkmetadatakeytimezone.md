---
title: "HKMetadataKeyTimeZone"
path: /documentation/healthkit/hkmetadatakeytimezone
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeytimezone
kind: var
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKMetadataKeyTimeZone

*Global Variable*

The user’s time zone when the HealthKit object was created.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
let HKMetadataKeyTimeZone: String
```

## Discussion

This key takes a string value compatible with the [`NSTimeZone`](../foundation/nstimezone.md) class’s [`timeZoneWithName:`](../foundation/nstimezone/timezonewithname_~7fe0e4.md) method. For best results when analyzing sleep samples, it’s recommended that you store time zone metadata with your sleep sample data.

## See Also

### General Keys

- [`HKMetadataKeyExternalUUID`](hkmetadatakeyexternaluuid.md) — A unique identifier for an HKObject that is set by its source.
- [`HKMetadataKeyWasUserEntered`](hkmetadatakeywasuserentered.md) — A key that indicates whether the sample was entered by the user.
- [`HKMetadataKeyQuantityClampedToLowerBound`](hkmetadatakeyquantityclampedtolowerbound.md)
- [`HKMetadataKeyQuantityClampedToUpperBound`](hkmetadatakeyquantityclampedtoupperbound.md)
