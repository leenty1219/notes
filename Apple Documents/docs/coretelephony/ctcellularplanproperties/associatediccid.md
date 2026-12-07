---
title: "associatedIccid"
path: /documentation/coretelephony/ctcellularplanproperties/associatediccid
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanproperties/associatediccid
kind: property
module: Core Telephony
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# associatedIccid

*Instance Property*

The integrated circuit card identifier (ICCID) that identifies a SIM.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
var associatedIccid: String? { get set }
```

## See Also

### Getting the eSIM properties

- [`simCapability`](simcapability.md) — The available type of cellular plan that your eSIM supports.
- [`supportedRegionCodes`](supportedregioncodes-yhu5.md) — The available regions that your eSIM supports.
- [`CTCellularPlanProperties.lifecycle`](lifecycle.md) — A type that contains lifecycle details for a time-limited cellular plan.
- [`lifecycleProperties`](lifecycleproperties.md) — The lifecycle details for a time-limited cellular plan.
