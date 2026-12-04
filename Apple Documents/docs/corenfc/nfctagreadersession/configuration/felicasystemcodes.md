---
title: "feliCaSystemCodes"
path: /documentation/corenfc/nfctagreadersession/configuration/felicasystemcodes
url: https://developer.apple.com/documentation/corenfc/nfctagreadersession/configuration/felicasystemcodes
kind: property
module: Core NFC
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+"
---

# feliCaSystemCodes

*Instance Property*

List of FeliCa System Codes to be used in tag detection when NFCTagReaderSession is configured with PollingOption.iso18092 option. Entries must be specified in “com.apple.developer.nfc.readersession.felica.systemcodes” in Info.plist; all unknown / not matched entries will be dropped. An empty array indicates all system codes specified in Info.plist will be used.  Subsequent duplicate elements will get dropped.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+

```swift
var feliCaSystemCodes: [String]
```
