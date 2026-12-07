---
title: "supportsURL(_:)"
path: /documentation/safariservices/ssreadinglist/supportsurl(_:)
url: https://developer.apple.com/documentation/safariservices/ssreadinglist/supportsurl(_:)
kind: method
module: Safari Services
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# supportsURL(_:)

*Type Method*

Determines whether a URL can be added to the Reading List.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
class func supportsURL(_ URL: URL) -> Bool
```

## Parameters

- `URL`: The URL to be tested for Reading List support.

## Return Value

If [`true`](../../swift/true.md), then the URL is supported by Reading List; otherwise, [`false`](../../swift/false.md).

## Discussion

Use this method to determine whether to display a Reading List button in your app.
