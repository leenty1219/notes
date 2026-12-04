---
title: "thermalStateDidChangeNotification"
path: /documentation/foundation/processinfo/thermalstatedidchangenotification
url: https://developer.apple.com/documentation/foundation/processinfo/thermalstatedidchangenotification
kind: property
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.10.3+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# thermalStateDidChangeNotification

*Type Property*

Posts when the thermal state of the system changes.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.10.3+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class let thermalStateDidChangeNotification: NSNotification.Name
```

## Discussion

The notification object is a [`ProcessInfo`](../processinfo.md) instance.

To receive [`thermalStateDidChangeNotification`](thermalstatedidchangenotification.md), you must access the [`thermalState`](thermalstate-swift.property.md) prior to registering for the notification.

## See Also

### Working with notifications

- [`NSProcessInfoPowerStateDidChange`](../nsnotification/name-swift.struct/nsprocessinfopowerstatedidchange.md) — Posts when the power state of a device changes.
