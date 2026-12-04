---
title: "simCapability"
path: /documentation/coretelephony/ctcellularplanproperties/simcapability
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanproperties/simcapability
kind: property
module: Core Telephony
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# simCapability

*Instance Property*

The available type of cellular plan that your eSIM supports.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
var simCapability: CTCellularPlanCapability { get set }
```

## Discussion

Use to define whether your eSIM is capable of data only or data and voice. Refer to [`CTCellularPlanCapability.dataOnly`](../ctcellularplancapability/dataonly.md) or [`CTCellularPlanCapability.dataAndVoice`](../ctcellularplancapability/dataandvoice.md).

## See Also

### Getting the eSIM properties

- [`associatedIccid`](associatediccid.md) — The integrated circuit card identifier (ICCID) that identifies a SIM.
- [`supportedRegionCodes`](supportedregioncodes-yhu5.md) — The available regions that your eSIM supports.
- [`CTCellularPlanProperties.lifecycle`](lifecycle.md) — A type that contains lifecycle details for a time-limited cellular plan.
- [`lifecycleProperties`](lifecycleproperties.md) — The lifecycle details for a time-limited cellular plan.
