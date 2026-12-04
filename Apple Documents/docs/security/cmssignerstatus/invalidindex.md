---
title: "CMSSignerStatus.invalidIndex"
path: /documentation/security/cmssignerstatus/invalidindex
url: https://developer.apple.com/documentation/security/cmssignerstatus/invalidindex
kind: case
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# CMSSignerStatus.invalidIndex

*Case*

The specified value for the signer index (`signerIndex` parameter) is greater than the number of signers of the message minus one (`signerIndex > (numSigners – 1)`).

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
case invalidIndex
```
