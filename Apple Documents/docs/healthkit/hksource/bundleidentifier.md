---
title: "bundleIdentifier"
path: /documentation/healthkit/hksource/bundleidentifier
url: https://developer.apple.com/documentation/healthkit/hksource/bundleidentifier
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# bundleIdentifier

*Instance Property*

The source’s bundle identifier.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var bundleIdentifier: String { get }
```

## Discussion

For apps, this property holds the app’s bundle identifier. For supported Bluetooth LE devices, this property holds a UUID for the device.

## See Also

### Getting Property Data

- [`name`](name.md) — The source’s name.
