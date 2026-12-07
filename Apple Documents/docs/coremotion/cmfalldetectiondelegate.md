---
title: "CMFallDetectionDelegate"
path: /documentation/coremotion/cmfalldetectiondelegate
url: https://developer.apple.com/documentation/coremotion/cmfalldetectiondelegate
kind: protocol
module: Core Motion
platforms: "watchOS 7.2+"
---

# CMFallDetectionDelegate

*Protocol*

A delegate that receives information about fall detection events and authorization status changes.

**Availability:** watchOS 7.2+

```swift
protocol CMFallDetectionDelegate : NSObjectProtocol
```

## Topics

### Detecting Falls

- [`fallDetectionManager(_:didDetect:completionHandler:)`](cmfalldetectiondelegate/falldetectionmanager(__diddetect_completionhandler_)~3492ba.md) — Indicates a fall detection event occurred.

### Detecting Authorization Changes

- [`fallDetectionManagerDidChangeAuthorization(_:)`](cmfalldetectiondelegate/falldetectionmanagerdidchangeauthorization(__)~a0745d.md) — Indicates the fall detection authorization status changed.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Fall detection

- [`CMFallDetectionManager`](cmfalldetectionmanager.md) — An object for managing fall detection events.
- [`CMFallDetectionEvent`](cmfalldetectionevent.md) — An object that contains data about a fall detection event.
- [`NSFallDetectionUsageDescription`](../bundleresources/information-property-list/nsfalldetectionusagedescription.md) — A message to the user that explains the app’s request for permission to access fall detection event data.
