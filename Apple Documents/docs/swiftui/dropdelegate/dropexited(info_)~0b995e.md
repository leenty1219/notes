---
title: "dropExited(info:)"
path: /documentation/swiftui/dropdelegate/dropexited(info:)
url: https://developer.apple.com/documentation/swiftui/dropdelegate/dropexited(info:)
kind: method
module: SwiftUI
platforms: "iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, visionOS 1.0+"
---

# dropExited(info:)

*Instance Method*

Tells the delegate a validated drop operation has exited the modified view.

**Availability:** iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, visionOS 1.0+

```swift
@MainActor @preconcurrency func dropExited(info: DropInfo)
```

## Discussion

The default implementation does nothing.

## Default Implementations

### DropDelegate Implementations

- [`dropExited(info:)`](dropexited(info_)-7w9t2~23a933.md) — Tells the delegate a validated drop operation has exited the modified view.

## See Also

### Receiving drop information

- [`dropEntered(info:)`](dropentered(info_)~c4b9e4.md) — Tells the delegate a validated drop has entered the modified view.
- [`dropUpdated(info:)`](dropupdated(info_)~b9d7bc.md) — Tells the delegate that a validated drop moved inside the modified view.
- [`validateDrop(info:)`](validatedrop(info_)~904e9c.md) — Tells the delegate that a drop containing items conforming to one of the expected types entered a view that accepts drops.
- [`performDrop(info:)`](performdrop(info_)~f72e76.md) — Tells the delegate it can request the item provider data from the given information.
