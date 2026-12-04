---
title: "expectedResponseLength"
path: /documentation/corenfc/nfciso7816apdu/expectedresponselength
url: https://developer.apple.com/documentation/corenfc/nfciso7816apdu/expectedresponselength
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# expectedResponseLength

*Instance Property*

The expected response data length (Le) in bytes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
var expectedResponseLength: Int { get }
```

## Discussion

Setting [`expectedResponseLength`](expectedresponselength.md) with a value less than 0 means the Le field is absent.
