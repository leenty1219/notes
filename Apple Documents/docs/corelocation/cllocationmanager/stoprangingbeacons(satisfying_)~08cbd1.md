---
title: "stopRangingBeacons(satisfying:)"
path: /documentation/corelocation/cllocationmanager/stoprangingbeacons(satisfying:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/stoprangingbeacons(satisfying:)
kind: method
module: Core Location
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# stopRangingBeacons(satisfying:)

*Instance Method*

Stops the delivery of notifications for the specified beacon constraints.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
func stopRangingBeacons(satisfying constraint: CLBeaconIdentityConstraint)
```

## Parameters

- `constraint`: A [`CLBeaconIdentityConstraint`](../clbeaconidentityconstraint.md) constraint.

## See Also

### Performing beacon ranging

- [`startRangingBeacons(satisfying:)`](startrangingbeacons(satisfying_)~1fae41.md) — Starts the delivery of notifications for the specified beacon constraints.
- [`rangedBeaconConstraints`](rangedbeaconconstraints.md) — The set of beacon constraints currently being tracked using ranging.
