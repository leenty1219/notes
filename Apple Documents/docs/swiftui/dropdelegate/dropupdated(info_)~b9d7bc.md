---
title: "dropUpdated(info:)"
path: /documentation/swiftui/dropdelegate/dropupdated(info:)
url: https://developer.apple.com/documentation/swiftui/dropdelegate/dropupdated(info:)
kind: method
module: SwiftUI
platforms: "iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, visionOS 1.0+"
---

# dropUpdated(info:)

*Instance Method*

Tells the delegate that a validated drop moved inside the modified view.

**Availability:** iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, visionOS 1.0+

```swift
@MainActor @preconcurrency func dropUpdated(info: DropInfo) -> DropProposal?
```

## Discussion

Use this method to return a drop proposal containing the operation the delegate intends to perform at the drop [`location`](../dropinfo/location.md). The default implementation of this method returns `nil`, which tells the drop to use the last valid returned value or else [`DropOperation.copy`](../dropoperation/copy.md).

## Default Implementations

### DropDelegate Implementations

- [`dropUpdated(info:)`](dropupdated(info_)-2mktz~5350a3.md) — Tells the delegate that a validated drop moved inside the modified view.

## See Also

### Receiving drop information

- [`dropEntered(info:)`](dropentered(info_)~c4b9e4.md) — Tells the delegate a validated drop has entered the modified view.
- [`dropExited(info:)`](dropexited(info_)~0b995e.md) — Tells the delegate a validated drop operation has exited the modified view.
- [`validateDrop(info:)`](validatedrop(info_)~904e9c.md) — Tells the delegate that a drop containing items conforming to one of the expected types entered a view that accepts drops.
- [`performDrop(info:)`](performdrop(info_)~f72e76.md) — Tells the delegate it can request the item provider data from the given information.
