---
title: "manager(_:didUpdate:)"
path: /documentation/coremotion/cmwatersubmersionmanagerdelegate/manager(_:didupdate:)-6qux6
url: https://developer.apple.com/documentation/coremotion/cmwatersubmersionmanagerdelegate/manager(_:didupdate:)-6qux6
kind: method
module: Core Motion
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# manager(_:didUpdate:)

*Instance Method*

Tells the delegate when a water submersion event occurs.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
optional func manager(_ manager: CMWaterSubmersionManager, didUpdate event: CMWaterSubmersionEvent)
```

## Parameters

- `manager`: The manager for water submersion data.
- `event`: An event indicating that the submersion state has changed.

## Discussion

Implement this method to respond to changes in the device’s submersion state.

```swift
nonisolated func manager(_ manager: CMWaterSubmersionManager, didUpdate event: CMWaterSubmersionEvent) {

    let submerged: Bool?
    switch event.state {
    case .unknown:
        logger.info("*** Received an unknown event ***")
        submerged = nil

    case .notSubmerged:
        logger.info("*** Not Submerged Event ***")
        submerged = false

    case .submerged:
        logger.info("*** Submerged Event ***")
        submerged = true

    @unknown default:
        fatalError("*** unknown event received: \(event.state) ***")
    }

    Task {
        await myAdd(event: event)
        if let submerged {
            await mySet(submerged: submerged)
        }
    }
}
```

## See Also

### Receiving updates

- [`manager(_:didUpdate:)`](manager(__didupdate_)-7nhjb~b5e963.md) — Provides the delegate with a new set of pressure and depth measurements.
- [`manager(_:didUpdate:)`](manager(__didupdate_)-18wua~ea4ea1.md) — Provides the delegate with updated water temperature data.
- [`manager(_:errorOccurred:)`](manager(__erroroccurred_)~0ab098.md) — Tells the delegate when an error occurs.
