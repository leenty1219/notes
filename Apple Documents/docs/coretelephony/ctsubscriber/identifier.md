---
title: "identifier"
path: /documentation/coretelephony/ctsubscriber/identifier
url: https://developer.apple.com/documentation/coretelephony/ctsubscriber/identifier
kind: property
module: Core Telephony
platforms: "iOS 12.1+, iPadOS 12.1+, Mac Catalyst 12.1+"
---

# identifier

*Instance Property*

An implementation-defined identifier used to correlate this subscriber with information vended by other APIs.

**Availability:** iOS 12.1+, iPadOS 12.1+, Mac Catalyst 12.1+

```swift
var identifier: String { get }
```

## Discussion

The format of the identifier can change across software releases. Therefore, do not persist this identifier.
