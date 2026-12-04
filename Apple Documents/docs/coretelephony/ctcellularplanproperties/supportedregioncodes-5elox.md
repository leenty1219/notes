---
title: "supportedRegionCodes"
path: /documentation/coretelephony/ctcellularplanproperties/supportedregioncodes-5elox
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanproperties/supportedregioncodes-5elox
kind: property
module: Core Telephony
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# supportedRegionCodes

*Instance Property*

The available regions that your eSIM supports.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```occ
@property (nonatomic, readwrite, nonnull) NSArray<NSString *> * supportedRegionCodes;
```

## Discussion

Use 2-letter country codes as defined per [ISO 3166-1 alpha-2](https://www.iso.org/obp/ui/#search/code/)

## See Also

### Getting the eSIM properties

- [`associatedIccid`](associatediccid.md) — The integrated circuit card identifier (ICCID) that identifies a SIM.
- [`simCapability`](simcapability.md) — The available type of cellular plan that your eSIM supports.
- [`CTCellularPlanProperties.lifecycle`](lifecycle.md) — A type that contains lifecycle details for a time-limited cellular plan.
- [`lifecycleProperties`](lifecycleproperties.md) — The lifecycle details for a time-limited cellular plan.
