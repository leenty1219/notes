---
title: "manager(_:errorOccurred:)"
path: /documentation/coremotion/cmwatersubmersionmanagerdelegate/manager(_:erroroccurred:)
url: https://developer.apple.com/documentation/coremotion/cmwatersubmersionmanagerdelegate/manager(_:erroroccurred:)
kind: method
module: Core Motion
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# manager(_:errorOccurred:)

*Instance Method*

Tells the delegate when an error occurs.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
optional func manager(_ manager: CMWaterSubmersionManager, errorOccurred error: any Error)
```

## Parameters

- `manager`: The manager for water submersion data.
- `error`: An error object that contains information about the error.

## Mentioned in

- [Accessing submersion data](../accessing-submersion-data.md)

## Discussion

Implement this method to respond to errors.

```swift
// Respond to errors.
nonisolated func manager(_ manager: CMWaterSubmersionManager, errorOccurred error: Error) {
    logger.error("*** An error occurred: \(error.localizedDescription) ***")
}
```

## See Also

### Receiving updates

- [`manager(_:didUpdate:)`](manager(__didupdate_)-6qux6~55c59f.md) — Tells the delegate when a water submersion event occurs.
- [`manager(_:didUpdate:)`](manager(__didupdate_)-7nhjb~b5e963.md) — Provides the delegate with a new set of pressure and depth measurements.
- [`manager(_:didUpdate:)`](manager(__didupdate_)-18wua~ea4ea1.md) — Provides the delegate with updated water temperature data.
