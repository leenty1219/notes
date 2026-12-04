---
title: "timestamp"
path: /documentation/coremotion/cmlogitem/timestamp
url: https://developer.apple.com/documentation/coremotion/cmlogitem/timestamp
kind: property
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# timestamp

*Instance Property*

The time when the logged item is valid.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
var timestamp: TimeInterval { get }
```

## Mentioned in

- [Getting processed device-motion data](../getting-processed-device-motion-data.md)

## Discussion

The timestamp is the amount of time in seconds since the device booted.
