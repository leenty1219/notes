---
title: "kSecCodeInfoStatus"
path: /documentation/security/kseccodeinfostatus
url: https://developer.apple.com/documentation/security/kseccodeinfostatus
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoStatus

*Global Variable*

A key whose value is the set of code status flags for the running code.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoStatus: CFString
```

## Discussion

The value is a [`CFNumber`](../corefoundation/cfnumber.md) object. This is a snapshot taken at the time the function is executed and may be out of date by the time you examine it. Note, however, that some flag values cannot be changed and are therefore permanently reliable. See [`SecCodeStatus`](seccodestatus.md) for a list of possible values.

Specify the [`kSecCSDynamicInformation`](kseccsdynamicinformation.md) flag when calling the [`SecCodeCopySigningInformation(_:_:_:)`](seccodecopysigninginformation(______)~ff38b3.md) function to get this information.
