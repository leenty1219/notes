---
title: "name"
path: /documentation/healthkit/hksource/name
url: https://developer.apple.com/documentation/healthkit/hksource/name
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# name

*Instance Property*

The source’s name.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var name: String { get }
```

## Discussion

For apps, this property holds a localized name for the app. For supported Bluetooth LE devices, this property holds whatever string the device reports as its name.

## See Also

### Getting Property Data

- [`bundleIdentifier`](bundleidentifier.md) — The source’s bundle identifier.
