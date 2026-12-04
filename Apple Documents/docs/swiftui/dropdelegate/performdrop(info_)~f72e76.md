---
title: "performDrop(info:)"
path: /documentation/swiftui/dropdelegate/performdrop(info:)
url: https://developer.apple.com/documentation/swiftui/dropdelegate/performdrop(info:)
kind: method
module: SwiftUI
platforms: "iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, visionOS 1.0+"
---

# performDrop(info:)

*Instance Method*

Tells the delegate it can request the item provider data from the given information.

**Availability:** iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, visionOS 1.0+

```swift
@MainActor @preconcurrency func performDrop(info: DropInfo) -> Bool
```

## Return Value

A Boolean that is `true` if the drop was successful, `false` otherwise.

## Discussion

Incorporate the received data into your app’s data model as appropriate.

Make sure to start loading the contents of `NSItemProvider` instances from [`DropInfo`](../dropinfo.md) within the scope of this method. Do not perform loading asynchronously on a different actor. Loading the contents may finish later, but it must start here. For security reasons, the drop receiver can access the dropped payload only before this method returns.

## See Also

### Receiving drop information

- [`dropEntered(info:)`](dropentered(info_)~c4b9e4.md) — Tells the delegate a validated drop has entered the modified view.
- [`dropExited(info:)`](dropexited(info_)~0b995e.md) — Tells the delegate a validated drop operation has exited the modified view.
- [`dropUpdated(info:)`](dropupdated(info_)~b9d7bc.md) — Tells the delegate that a validated drop moved inside the modified view.
- [`validateDrop(info:)`](validatedrop(info_)~904e9c.md) — Tells the delegate that a drop containing items conforming to one of the expected types entered a view that accepts drops.
