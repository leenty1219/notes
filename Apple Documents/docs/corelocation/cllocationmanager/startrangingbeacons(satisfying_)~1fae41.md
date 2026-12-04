---
title: "startRangingBeacons(satisfying:)"
path: /documentation/corelocation/cllocationmanager/startrangingbeacons(satisfying:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/startrangingbeacons(satisfying:)
kind: method
module: Core Location
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# startRangingBeacons(satisfying:)

*Instance Method*

Starts the delivery of notifications for the specified beacon constraints.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
func startRangingBeacons(satisfying constraint: CLBeaconIdentityConstraint)
```

## Parameters

- `constraint`: A [`CLBeaconIdentityConstraint`](../clbeaconidentityconstraint.md) constraint.

## See Also

### Performing beacon ranging

- [`stopRangingBeacons(satisfying:)`](stoprangingbeacons(satisfying_)~08cbd1.md) — Stops the delivery of notifications for the specified beacon constraints.
- [`rangedBeaconConstraints`](rangedbeaconconstraints.md) — The set of beacon constraints currently being tracked using ranging.
