---
title: "waterSubmersionAvailable"
path: /documentation/coremotion/cmwatersubmersionmanager/watersubmersionavailable
url: https://developer.apple.com/documentation/coremotion/cmwatersubmersionmanager/watersubmersionavailable
kind: property
module: Core Motion
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# waterSubmersionAvailable

*Type Property*

A Boolean value indicating whether the current device supports the submersion manager.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
class var waterSubmersionAvailable: Bool { get }
```

## Mentioned in

- [Accessing submersion data](../accessing-submersion-data.md)

## Discussion

On Apple Watch Ultra, the system sets `waterSubmersionAvailable` to [`true`](../../swift/true.md). On all other devices and in Simulator, the system sets it to [`false`](../../swift/false.md).

## See Also

### Checking availability and authorization

- [`authorizationStatus`](authorizationstatus.md) — A value indicating whether the app has user authorization to receive submersion data.
