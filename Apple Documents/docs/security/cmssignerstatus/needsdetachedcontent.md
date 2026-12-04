---
title: "CMSSignerStatus.needsDetachedContent"
path: /documentation/security/cmssignerstatus/needsdetachedcontent
url: https://developer.apple.com/documentation/security/cmssignerstatus/needsdetachedcontent
kind: case
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# CMSSignerStatus.needsDetachedContent

*Case*

The message was signed but has detached content. You must call the [`CMSDecoderSetDetachedContent(_:_:)`](../cmsdecodersetdetachedcontent(____)~8303aa.md) function before ascertaining the signature status.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
case needsDetachedContent
```
