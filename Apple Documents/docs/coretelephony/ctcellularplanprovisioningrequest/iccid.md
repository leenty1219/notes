---
title: "iccid"
path: /documentation/coretelephony/ctcellularplanprovisioningrequest/iccid
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanprovisioningrequest/iccid
kind: property
module: Core Telephony
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+"
---

# iccid

*Instance Property*

The provisioning request’s Integrated Circuit Card Identifier (ICCID).

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+

```swift
var iccid: String? { get set }
```

## Discussion

This property is optional.

## See Also

### Specifying Request Properties

- [`address`](address.md) — The address of the carrier network’s eSIM server.
- [`confirmationCode`](confirmationcode.md) — The provisioning request’s confirmation code, provided by the network operator when initiating an eSIM download.
- [`eid`](eid.md) — The provisioning request’s eUICC identifier (EID).
- [`matchingID`](matchingid.md) — The provisioning request’s matching identifier (MatchingID).
- [`oid`](oid.md) — The provisioning request’s Object Identifier (OID).
