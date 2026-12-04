---
title: "address"
path: /documentation/coretelephony/ctcellularplanprovisioningrequest/address
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanprovisioningrequest/address
kind: property
module: Core Telephony
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+"
---

# address

*Instance Property*

The address of the carrier network’s eSIM server.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+

```swift
var address: String { get set }
```

## Discussion

The destination server must support the SMDP+ standard.

You must set this property for the request to be valid.

## See Also

### Specifying Request Properties

- [`confirmationCode`](confirmationcode.md) — The provisioning request’s confirmation code, provided by the network operator when initiating an eSIM download.
- [`eid`](eid.md) — The provisioning request’s eUICC identifier (EID).
- [`iccid`](iccid.md) — The provisioning request’s Integrated Circuit Card Identifier (ICCID).
- [`matchingID`](matchingid.md) — The provisioning request’s matching identifier (MatchingID).
- [`oid`](oid.md) — The provisioning request’s Object Identifier (OID).
