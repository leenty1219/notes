---
title: "readingAvailable"
path: /documentation/corenfc/nfcreadersession-swift.class/readingavailable
url: https://developer.apple.com/documentation/corenfc/nfcreadersession-swift.class/readingavailable
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# readingAvailable

*Type Property*

A Boolean value that determines whether the device supports NFC tag reading.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
class var readingAvailable: Bool { get }
```

## Discussion

Before creating a reader session, always check the [`readingAvailable`](readingavailable.md) property to determine whether the user’s device supports scanning for and detecting NFC tags.
