---
title: "requiresPerObjectAuthorization()"
path: /documentation/healthkit/hkobjecttype/requiresperobjectauthorization()
url: https://developer.apple.com/documentation/healthkit/hkobjecttype/requiresperobjectauthorization()
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# requiresPerObjectAuthorization()

*Instance Method*

Returns a Boolean that indicates whether the data type requires per-object authorization.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
func requiresPerObjectAuthorization() -> Bool
```

## Discussion

If this method returns [`true`](../../swift/true.md), you must call [`requestPerObjectReadAuthorization(for:predicate:completion:)`](../hkhealthstore/requestperobjectreadauthorization(for_predicate_completion_)~08d84a.md) each time you want to query for the data type. The user can then select the individual samples that the app has permission to read. The system always prompts the user for permission, regardless of whether they’ve previously granted permission.

> **Important**
>
>  Using the [`requestAuthorization(toShare:read:)`](../hkhealthstore/requestauthorization(toshare_read_)~7d20e3.md) method to request read access to any data types that require per-object authorization fails with an [`HKError.Code.errorInvalidArgument`](../hkerror/code/errorinvalidargument.md) error.

## See Also

### Related Documentation

- [`HKPrescriptionType`](../hkprescriptiontype.md) — A type that identifies samples that store a prescription.
- [`HKVisionPrescriptionTypeIdentifier`](../hkvisionprescriptiontypeidentifier.md) — A type identifier for vision prescription samples.

### Getting property data

- [`identifier`](identifier.md) — A unique string identifying the HealthKit object type.
