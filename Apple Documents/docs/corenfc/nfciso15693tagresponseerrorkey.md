---
title: "NFCISO15693TagResponseErrorKey"
path: /documentation/corenfc/nfciso15693tagresponseerrorkey
url: https://developer.apple.com/documentation/corenfc/nfciso15693tagresponseerrorkey
kind: var
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# NFCISO15693TagResponseErrorKey

*Global Variable*

A user information dictionary key indicating that a tag responded with a command error.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
let NFCISO15693TagResponseErrorKey: String
```

## Discussion

Check for the presence of this key in the [`userInfo`](../foundation/nserror/userinfo.md) dictionary of an [`NSError`](../foundation/nserror.md) object to determine whether a tag responded with a command error. When a command error occurs, the [`code`](../foundation/nserror/code.md) property contains an error code defined in the ISO15693-3 specification.
