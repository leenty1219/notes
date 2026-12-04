---
title: "isSIMInserted"
path: /documentation/coretelephony/ctsubscriber/issiminserted
url: https://developer.apple.com/documentation/coretelephony/ctsubscriber/issiminserted
kind: property
module: Core Telephony
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+"
---

# isSIMInserted

*Instance Property*

A Boolean property that indicates whether a SIM is present.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+

```swift
var isSIMInserted: Bool { get }
```

## Discussion

This value property is `true` if the system finds a SIM matching the `Info.plist` carrier information (MCC / MNC / GID1 / GID2).
