---
title: "rangedBeaconConstraints"
path: /documentation/corelocation/cllocationmanager/rangedbeaconconstraints
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/rangedbeaconconstraints
kind: property
module: Core Location
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# rangedBeaconConstraints

*Instance Property*

The set of beacon constraints currently being tracked using ranging.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
var rangedBeaconConstraints: Set<CLBeaconIdentityConstraint> { get }
```

## See Also

### Performing beacon ranging

- [`startRangingBeacons(satisfying:)`](startrangingbeacons(satisfying_)~1fae41.md) — Starts the delivery of notifications for the specified beacon constraints.
- [`stopRangingBeacons(satisfying:)`](stoprangingbeacons(satisfying_)~08cbd1.md) — Stops the delivery of notifications for the specified beacon constraints.
