---
title: "searchableIndexDidFinishThrottle(_:)"
path: /documentation/corespotlight/cssearchableindexdelegate/searchableindexdidfinishthrottle(_:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableindexdelegate/searchableindexdidfinishthrottle(_:)
kind: method
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# searchableIndexDidFinishThrottle(_:)

*Instance Method*

Tells the delegate that the index throttling has finished.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
optional func searchableIndexDidFinishThrottle(_ searchableIndex: CSSearchableIndex)
```

## Parameters

- `searchableIndex`: The index that was throttled.

## Discussion

If the system previously throttled the indexing process for your app, it calls this method when throttling ends. For example, it might call this method after someone plugs in their device to charge it. Use this method to resume your app’s standard indexing behavior.

## See Also

### Monitoring Spotlight status

- [`searchableIndexDidThrottle(_:)`](searchableindexdidthrottle(__)~58f5f8.md) — Tells the delegate that indexing is being throttled.
