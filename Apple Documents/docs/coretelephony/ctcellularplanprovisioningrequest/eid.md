---
title: "eid"
path: /documentation/coretelephony/ctcellularplanprovisioningrequest/eid
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanprovisioningrequest/eid
kind: property
module: Core Telephony
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+"
---

# eid

*Instance Property*

The provisioning request’s eUICC identifier (EID).

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+

```swift
var eid: String? { get set }
```

## Discussion

This property is optional.

## See Also

### Specifying Request Properties

- [`address`](address.md) — The address of the carrier network’s eSIM server.
- [`confirmationCode`](confirmationcode.md) — The provisioning request’s confirmation code, provided by the network operator when initiating an eSIM download.
- [`iccid`](iccid.md) — The provisioning request’s Integrated Circuit Card Identifier (ICCID).
- [`matchingID`](matchingid.md) — The provisioning request’s matching identifier (MatchingID).
- [`oid`](oid.md) — The provisioning request’s Object Identifier (OID).
