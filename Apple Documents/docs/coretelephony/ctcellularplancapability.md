---
title: "CTCellularPlanCapability"
path: /documentation/coretelephony/ctcellularplancapability
url: https://developer.apple.com/documentation/coretelephony/ctcellularplancapability
kind: enum
module: Core Telephony
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 10.10+"
---

# CTCellularPlanCapability

*Enumeration*

The type of cellular plan available for an eSIM.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 10.10+

```swift
enum CTCellularPlanCapability
```

## Topics

### Defining cellular data plans

- [`init(rawValue:)`](ctcellularplancapability/init(rawvalue_)~856649.md) — Creates a new instance with the specified raw value.
- [`CTCellularPlanCapability.dataAndVoice`](ctcellularplancapability/dataandvoice.md) — The cellular plan is available for data and voice.
- [`CTCellularPlanCapability.dataOnly`](ctcellularplancapability/dataonly.md) — The cellular plan is available for data only.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### eSIM

- [`CTCellularPlanProvisioning`](ctcellularplanprovisioning.md) — An object you use to download and install a carrier eSIM.
- [`CTCellularPlanProvisioningRequest`](ctcellularplanprovisioningrequest.md) — A request specifying an eSIM to download and install.
- [`CTCellularPlanProperties`](ctcellularplanproperties.md) — An object you use for an eSIM.
