---
title: "length"
path: /documentation/corenfc/nfcndefmessage/length
url: https://developer.apple.com/documentation/corenfc/nfcndefmessage/length
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# length

*Instance Property*

The length, in bytes, of the NDEF message when stored on an NFC tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
var length: Int { get }
```

## Discussion

The maximum length of an NDEF message is 128 KB.
