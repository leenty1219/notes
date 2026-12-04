---
title: "validateDrop(info:)"
path: /documentation/swiftui/dropdelegate/validatedrop(info:)
url: https://developer.apple.com/documentation/swiftui/dropdelegate/validatedrop(info:)
kind: method
module: SwiftUI
platforms: "iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, visionOS 1.0+"
---

# validateDrop(info:)

*Instance Method*

Tells the delegate that a drop containing items conforming to one of the expected types entered a view that accepts drops.

**Availability:** iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, visionOS 1.0+

```swift
@MainActor @preconcurrency func validateDrop(info: DropInfo) -> Bool
```

## Discussion

Specify the expected types when you apply the drop modifier to the view. The default implementation returns `true`.

## Default Implementations

### DropDelegate Implementations

- [`validateDrop(info:)`](validatedrop(info_)-1hqfh~ea627f.md) — Tells the delegate that a drop containing items conforming to one of the expected types entered a view that accepts drops.

## See Also

### Receiving drop information

- [`dropEntered(info:)`](dropentered(info_)~c4b9e4.md) — Tells the delegate a validated drop has entered the modified view.
- [`dropExited(info:)`](dropexited(info_)~0b995e.md) — Tells the delegate a validated drop operation has exited the modified view.
- [`dropUpdated(info:)`](dropupdated(info_)~b9d7bc.md) — Tells the delegate that a validated drop moved inside the modified view.
- [`performDrop(info:)`](performdrop(info_)~f72e76.md) — Tells the delegate it can request the item provider data from the given information.
