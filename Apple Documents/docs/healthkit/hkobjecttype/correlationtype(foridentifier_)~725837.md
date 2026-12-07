---
title: "correlationType(forIdentifier:)"
path: /documentation/healthkit/hkobjecttype/correlationtype(foridentifier:)
url: https://developer.apple.com/documentation/healthkit/hkobjecttype/correlationtype(foridentifier:)
kind: method
module: HealthKit
platforms: "iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 13.0+, visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# correlationType(forIdentifier:)

*Type Method*

Returns the shared correlation type for the provided identifier.

**Availability:** iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 13.0+, visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
class func correlationType(forIdentifier identifier: HKCorrelationTypeIdentifier) -> HKCorrelationType?
```

## Parameters

- `identifier`: A correlation type identifier. For a list of valid identifiers, see [`HKCorrelationTypeIdentifier`](../hkcorrelationtypeidentifier.md).

## Return Value

The shared [`HKCorrelationType`](../hkcorrelationtype.md) instance based on the provided identifier.

## Discussion

This method returns an instance of the [`HKCorrelationType`](../hkcorrelationtype.md) concrete subclass. HealthKit uses correlation types to create complex data objects that contain multiple values. Use correlation type instances to create correlation objects that you can save in the HealthKit store. For more information, see [`HKCorrelation`](../hkcorrelation.md).

## See Also

### Creating correlation types

- [`HKCorrelationTypeIdentifier`](../hkcorrelationtypeidentifier.md) — The identifiers that create correlation type objects.
