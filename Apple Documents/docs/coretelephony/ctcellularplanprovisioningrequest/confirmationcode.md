---
title: "confirmationCode"
path: /documentation/coretelephony/ctcellularplanprovisioningrequest/confirmationcode
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanprovisioningrequest/confirmationcode
kind: property
module: Core Telephony
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+"
---

# confirmationCode

*Instance Property*

The provisioning request’s confirmation code, provided by the network operator when initiating an eSIM download.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+

```swift
var confirmationCode: String? { get set }
```

## Discussion

This property is optional.

## See Also

### Specifying Request Properties

- [`address`](address.md) — The address of the carrier network’s eSIM server.
- [`eid`](eid.md) — The provisioning request’s eUICC identifier (EID).
- [`iccid`](iccid.md) — The provisioning request’s Integrated Circuit Card Identifier (ICCID).
- [`matchingID`](matchingid.md) — The provisioning request’s matching identifier (MatchingID).
- [`oid`](oid.md) — The provisioning request’s Object Identifier (OID).
