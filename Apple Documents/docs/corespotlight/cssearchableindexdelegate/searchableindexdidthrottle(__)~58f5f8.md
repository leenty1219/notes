---
title: "searchableIndexDidThrottle(_:)"
path: /documentation/corespotlight/cssearchableindexdelegate/searchableindexdidthrottle(_:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableindexdelegate/searchableindexdidthrottle(_:)
kind: method
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# searchableIndexDidThrottle(_:)

*Instance Method*

Tells the delegate that indexing is being throttled.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
optional func searchableIndexDidThrottle(_ searchableIndex: CSSearchableIndex)
```

## Parameters

- `searchableIndex`: The indexing that’s being throttled.

## Discussion

To save power, the system can reduce the amount of time it spends indexing your app’s items. For example, the system might throttle indexing if the device is running on battery only. The system calls this method to let you know when throttling occurs, so you can prioritize the items you want to index.

## See Also

### Monitoring Spotlight status

- [`searchableIndexDidFinishThrottle(_:)`](searchableindexdidfinishthrottle(__)~4a9c2b.md) — Tells the delegate that the index throttling has finished.
