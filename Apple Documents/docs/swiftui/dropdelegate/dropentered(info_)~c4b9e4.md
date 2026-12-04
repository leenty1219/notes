---
title: "dropEntered(info:)"
path: /documentation/swiftui/dropdelegate/dropentered(info:)
url: https://developer.apple.com/documentation/swiftui/dropdelegate/dropentered(info:)
kind: method
module: SwiftUI
platforms: "iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, visionOS 1.0+"
---

# dropEntered(info:)

*Instance Method*

Tells the delegate a validated drop has entered the modified view.

**Availability:** iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, visionOS 1.0+

```swift
@MainActor @preconcurrency func dropEntered(info: DropInfo)
```

## Discussion

The default implementation does nothing.

## Default Implementations

### DropDelegate Implementations

- [`dropEntered(info:)`](dropentered(info_)-2tqut~e2dfc9.md) — Tells the delegate a validated drop has entered the modified view.

## See Also

### Receiving drop information

- [`dropExited(info:)`](dropexited(info_)~0b995e.md) — Tells the delegate a validated drop operation has exited the modified view.
- [`dropUpdated(info:)`](dropupdated(info_)~b9d7bc.md) — Tells the delegate that a validated drop moved inside the modified view.
- [`validateDrop(info:)`](validatedrop(info_)~904e9c.md) — Tells the delegate that a drop containing items conforming to one of the expected types entered a view that accepts drops.
- [`performDrop(info:)`](performdrop(info_)~f72e76.md) — Tells the delegate it can request the item provider data from the given information.
