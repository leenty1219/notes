---
title: "range"
path: /documentation/corenfc/nfciso15693readmultipleblocksconfiguration/range
url: https://developer.apple.com/documentation/corenfc/nfciso15693readmultipleblocksconfiguration/range
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# range

*Instance Property*

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
var range: NSRange { get set }
```

## Discussion

Range to read in blocks.  Valid start index range is 0x00 to 0xFF.  Length shall not be 0.
