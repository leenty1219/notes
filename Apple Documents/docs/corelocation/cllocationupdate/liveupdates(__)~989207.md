---
title: "liveUpdates(_:)"
path: /documentation/corelocation/cllocationupdate/liveupdates(_:)
url: https://developer.apple.com/documentation/corelocation/cllocationupdate/liveupdates(_:)
kind: method
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# liveUpdates(_:)

*Type Method*

Tells Core Location to start delivering the location updates it produces for the configuration you specify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static func liveUpdates(_ configuration: CLLocationUpdate.LiveConfiguration = .default) -> CLLocationUpdate.Updates
```

## Parameters

- `configuration`: A configuration that describes the updates for the framework to deliver.

## Return Value

[`CLLocationUpdate.Updates`](updates.md) that meet the criteria you specify.

## Mentioned in

- [Creating a location push service extension](../creating-a-location-push-service-extension.md)

## See Also

### Receiving location updates

- [`CLLocationUpdate.LiveConfiguration`](liveconfiguration.md) — Values that indicate the kind of positioning updates the framework delivers.
- [`CLLocationUpdate.Updates`](updates.md) — A structure that represents an asynchronous sequence of location updates.
